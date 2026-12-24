with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Float_Ops;
with Ricemath_Sht.Spin;

package body Spin_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;

   package Sd is new Ricemath_Sht.Spin (Long_Float);
   package Ss is new Ricemath_Sht.Spin (Float);
   package Ops is new Ricemath_Sht.Float_Ops (Long_Float);

   use type Sd.Complex_Array;
   use type Sd.G.Complex_Variance;

   --  The name of the argument that an error names.
   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when others        => "other");

   function Arg (Row : Replay.Fixture_Row; I : Positive) return String
   is (Row.Args.Element (I));

   --  The replay of the fixture rows, with the tolerance of the Rust
   --  replay: 128 epsilon times the scale of the row.
   generic
      with package S is new Ricemath_Sht.Spin (<>);
   procedure Replay_For;

   procedure Replay_For is
      Eps  : constant Long_Float := Long_Float (S.Real'Epsilon);
      Rows : constant Replay.Rows_Result := Replay.Rows ("spin_value");
      Ring : constant Replay.Rows_Result := Replay.Rows ("equal_area_rings");
      V    : S.Real;
      St   : Error;
   begin
      Assert (Rows.Ok and Ring.Ok, "fixture rows of the spin functions");
      for Row of Rows.Items loop
         S.Spin_Value
           (Integer'Value (Arg (Row, 1)),
            Integer'Value (Arg (Row, 2)),
            Natural'Value (Arg (Row, 3)),
            S.Real (Fixture_Reader.Parse (Arg (Row, 4)).Value),
            V,
            St);
         Assert (St.Kind = Ok, "spin_value row " & Arg (Row, 3));
         Assert
           (Replay.Within
              (Long_Float (V),
               Fixture_Reader.Parse (Row.Value.Element (1)).Value,
               128.0 * Eps,
               Replay.Scale_Of (Row)),
            "spin_value "
            & Arg (Row, 1)
            & ";"
            & Arg (Row, 2)
            & ";"
            & Arg (Row, 3)
            & ";"
            & Arg (Row, 4));
      end loop;
      for Row of Ring.Items loop
         declare
            N      : constant Natural := Natural'Value (Arg (Row, 1));
            Valid  : Boolean;
            Want   : constant Fixture_Reader.Field_Vectors.Vector :=
              Replay.Items (Row.Value.Element (1), Valid);
            Output : S.Real_Array (0 .. 3 * (4 * N - 1) - 1);
         begin
            Assert (Valid, "ring values parse");
            S.Equal_Area_Rings (N, Output, St);
            Assert (St.Kind = Ok, "equal_area_rings runs");
            for K in Output'Range loop
               Assert
                 (Replay.Within
                    (Long_Float (Output (K)),
                     Fixture_Reader.Parse (Want.Element (K + 1)).Value,
                     128.0 * Eps,
                     Replay.Scale_Of (Row)),
                  "equal_area_rings " & Arg (Row, 1));
            end loop;
         end;
      end loop;
   end Replay_For;

   procedure Replay_Double is new Replay_For (Sd);
   procedure Replay_Single is new Replay_For (Ss);

   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Double;
      Replay_Single;
   end Check_Replay;

   type U64 is mod 2**64;

   --  A fixed pseudo-random sequence in (-1, 1).
   function Random (Seed : in out U64) return Long_Float is
   begin
      Seed := Seed * 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407;
      return Long_Float (Seed / 2**40) / 8_388_608.0 - 1.0;
   end Random;

   function Coefficients
     (Top : Natural; Seed : in out U64) return Sd.Complex_Array
   is
      Result : Sd.Complex_Array (0 .. (Top + 1) * (Top + 1) - 1);
   begin
      for C of Result loop
         C.Re := Random (Seed);
         C.Im := Random (Seed);
      end loop;
      return Result;
   end Coefficients;

   --  Port of rings_have_equal_area_pixels.
   procedure Check_Rings (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Sizes : constant array (1 .. 6) of Positive := [1, 2, 3, 5, 8, 16];
      St    : Error;
      Total : Natural;
   begin
      for N of Sizes loop
         declare
            Rings      : Sd.Real_Array (0 .. 3 * (4 * N - 1) - 1);
            Count      : Long_Float := 0.0;
            Cumulative : Long_Float := 0.0;
            Upper      : Long_Float := 1.0;
            Lower      : Long_Float;
            Mean       : Long_Float := 0.0;
         begin
            Sd.Equal_Area_Rings (N, Rings, St);
            Sd.Equal_Area_Pixels (N, Total, St);
            for K in 0 .. 4 * N - 2 loop
               Count := Count + Rings (3 * K + 1);
               Mean := Mean + Rings (3 * K) * Rings (3 * K + 1);
            end loop;
            Assert (Count = Long_Float (Total), "the rings hold all pixels");
            for K in 0 .. 2 * N - 2 loop
               Cumulative := Cumulative + Rings (3 * K + 1);
               Lower := 1.0 - 2.0 * Cumulative / Count;
               Assert
                 (abs (Rings (3 * K) - (Upper + Lower) / 2.0) < 1.0e-13,
                  "the band of the ring is its area");
               Upper := Lower;
            end loop;
            Assert (abs (Mean / Count) < 1.0e-13, "the mean of z is 0");
         end;
      end loop;
   end Check_Rings;

   --  Port of column_agrees_with_value_and_large_order_is_finite.
   procedure Check_Column_Value (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Orders : constant array (1 .. 4) of Integer := [-9, 0, 4, 300];
      St     : Error;
      V      : Long_Float;
      Col    : Sd.Real_Array (0 .. 4);
      Big    : Sd.Real_Array (0 .. 2);
   begin
      for Spin in -2 .. 2 loop
         for M of Orders loop
            Sd.Spin_Column (Spin, M, 1.3, Col, St);
            Assert (St.Kind = Ok, "column runs");
            for I in Col'Range loop
               Sd.Spin_Value
                 (Spin, M, Integer'Max (abs M, abs Spin) + I, 1.3, V, St);
               Assert (St.Kind = Ok and then V = Col (I), "value is column");
            end loop;
         end loop;
      end loop;
      Sd.Spin_Column (2, 3000, 1.5707963267948966, Big, St);
      Assert (St.Kind = Ok, "large order runs");
      for X of Big loop
         Assert (X = X and then abs X < 30.0, "large order is finite");
      end loop;
   end Check_Column_Value;

   --  Port of input_errors_name_the_argument.
   procedure Check_Input_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Out2   : Sd.Real_Array (0 .. 1);
      Empty  : Sd.Real_Array (1 .. 0);
      A      : constant Sd.Complex_Array (0 .. 3) := [others => (1.0, 0.0)];
      Map    : Sd.Complex_Array (0 .. 11) := [others => (0.0, 0.0)];
      Work   : Sd.Real_Array (0 .. 7) := [others => 0.0];
      Var    : Sd.Variance_Array (0 .. 11);
      Var4   : Sd.Variance_Array (0 .. 3);
      C      : Sd.Complex_Array (0 .. 3) := A;
      St     : Error;
      V      : Long_Float;
      Index  : Natural;
      Bad    : Sd.Complex_Array (0 .. 3) := A;
      Devs   : constant array (1 .. 3) of Long_Float :=
        [-1.0, Ops.Not_A_Number, Ops.Infinity];
      Triple : constant Sd.Real_Array (0 .. 2) := [others => 1.0];
   begin
      Sd.Spin_Column (3, 0, 1.0, Out2, St);
      Assert (Name_Of (St) = "spin", "spin of column");
      Sd.Spin_Column (0, 0, Ops.Infinity, Out2, St);
      Assert (Name_Of (St) = "theta", "theta");
      Sd.Spin_Column (0, 0, 1.0, Empty, St);
      Assert (Name_Of (St) = "out", "empty out");
      Sd.Spin_Column (0, 4096, 1.0, Out2, St);
      Assert (Name_Of (St) = "out", "out reaches above 4096");
      Sd.Spin_Column (0, 5000, 1.0, Out2, St);
      Assert (Name_Of (St) = "m", "m");
      Sd.Spin_Value (2, 0, 1, 1.0, V, St);
      Assert (Name_Of (St) = "degree", "degree");
      Sd.Equal_Area_Rings (0, Out2, St);
      Assert (Name_Of (St) = "n_side", "n_side of rings");
      Sd.Equal_Area_Rings (1, Out2, St);
      Assert (Name_Of (St) = "out", "length of rings");
      Sd.Spin_Synthesis (0, A (0 .. 2), 1, 1, Map, Work, St);
      Assert (Name_Of (St) = "coefficients", "coefficients length");
      Sd.Spin_Synthesis (0, A, 1, 1, Map (0 .. 4), Work, St);
      Assert (Name_Of (St) = "map", "map length");
      Sd.Spin_Synthesis (0, A, 1, 1, Map, Work (0 .. 1), St);
      Assert (Name_Of (St) = "scratch", "scratch length");
      Sd.Spin_Synthesis (-3, A, 1, 1, Map, Work, St);
      Assert (Name_Of (St) = "spin", "spin of synthesis");
      Sd.Spin_Synthesis (0, A, 1, 0, Map, Work, St);
      Assert (Name_Of (St) = "n_side", "n_side of synthesis");
      Bad (0).Re := Ops.Infinity;
      Sd.Spin_Synthesis (0, Bad, 1, 1, Map, Work, St);
      Assert (Name_Of (St) = "coefficients", "coefficients not finite");
      Sd.Spin_Analysis (0, Map (0 .. 3), 1, 1, C, Work, St);
      Assert (Name_Of (St) = "map", "map of analysis");
      Sd.Spin_Coefficient_Index (4097, 0, 0, Index, St);
      Assert (Name_Of (St) = "top", "top of index");
      Sd.Spin_Coefficient_Index (1, 2, 0, Index, St);
      Assert (Name_Of (St) = "l", "l of index");
      Sd.Spin_Coefficient_Index (1, 0, 1, Index, St);
      Assert (Name_Of (St) = "m", "m of index");
      for Dev of Devs loop
         Sd.Spin_Synthesis_U (0, A, [Dev], 1, 1, Map, Var, Work, St);
         Assert (Name_Of (St) = "std_dev", "std_dev of synthesis_u");
         Sd.Spin_Analysis_U (0, Map, [Dev], 1, 1, C, Var4, Work, St);
         Assert (Name_Of (St) = "std_dev", "std_dev of analysis_u");
      end loop;
      Sd.Spin_Synthesis_U (0, A, Triple, 1, 1, Map, Var, Work, St);
      Assert (Name_Of (St) = "std_dev", "std_dev length");
   end Check_Input_Errors;

   --  Port of the examples and of the bits of the u functions.
   procedure Check_Transforms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Top    : constant := 3;
      N_Side : constant := 2;
      Seed   : U64 := 11;
      A      : Sd.Complex_Array (0 .. (Top + 1) * (Top + 1) - 1);
      Dev    : Sd.Real_Array (0 .. 2 * A'Length - 1);
      Map    : Sd.Complex_Array (0 .. 47) := [others => (0.0, 0.0)];
      Plain  : Sd.Complex_Array (0 .. 47) := [others => (0.0, 0.0)];
      Var    : Sd.Variance_Array (0 .. 47);
      Zero   : Sd.Variance_Array (0 .. 47);
      Work   : Sd.Real_Array (0 .. Sd.Spin_Scratch_Len (Top) - 1);
      Spins  : constant array (1 .. 4) of Integer := [-2, 0, 1, 2];
      St     : Error;
   begin
      Assert (Sd.Spin_Scratch_Len (3) = 18, "scratch length");
      for Spin of Spins loop
         A := Coefficients (Top, Seed);
         for D of Dev loop
            D := abs Random (Seed);
         end loop;
         Sd.Spin_Synthesis (Spin, A, Top, N_Side, Plain, Work, St);
         Assert (St.Kind = Ok, "synthesis runs");
         Sd.Spin_Synthesis_U (Spin, A, Dev, Top, N_Side, Map, Var, Work, St);
         Assert (St.Kind = Ok, "synthesis_u runs");
         Assert (Map = Plain, "synthesis_u has the bits of synthesis");
         Sd.Spin_Synthesis_U
           (Spin, A, [0.0], Top, N_Side, Map, Zero, Work, St);
         Assert
           ((for all V of Zero => V = Sd.G.Variance_Zero),
            "zero std_dev gives zero variance");
         Assert ((for some V of Var => V.Re > 0.0), "variance is not zero");
      end loop;
   end Check_Transforms;

   --  Port of the error measure of analysis_error_is_measured_and_
   --  refinement_reduces_it, and of the examples of the Rust docs.
   procedure Check_Analysis (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N_Side : constant := 8;
      Top    : constant := 15;
      Spins  : constant array (1 .. 2) of Integer := [0, 2];
      St     : Error;

      function Error_Of (B, A : Sd.Complex_Array) return Long_Float is
         Size  : Long_Float := 0.0;
         Worst : Long_Float := 0.0;
      begin
         for K in A'Range loop
            Size := Long_Float'Max (Size, abs A (K).Re + abs A (K).Im);
            Worst :=
              Long_Float'Max
                (Worst, abs (B (K).Re - A (K).Re) + abs (B (K).Im - A (K).Im));
         end loop;
         return Worst / Size;
      end Error_Of;
   begin
      for Spin of Spins loop
         declare
            Seed    : U64 := 3;
            A       : Sd.Complex_Array := Coefficients (Top, Seed);
            Map     : Sd.Complex_Array (0 .. 12 * N_Side * N_Side - 1);
            Work    : Sd.Real_Array (0 .. Sd.Spin_Scratch_Len (Top) - 1);
            B       : Sd.Complex_Array (A'Range);
            Delta_B : Sd.Complex_Array (A'Range);
            Resid   : Sd.Complex_Array (Map'Range);
            Plain   : Long_Float;
            Refined : Long_Float;
            Index   : Natural;
         begin
            for L in 0 .. abs Spin - 1 loop
               for M in -L .. L loop
                  Sd.Spin_Coefficient_Index (Top, L, M, Index, St);
                  A (Index) := (0.0, 0.0);
               end loop;
            end loop;
            Sd.Spin_Synthesis (Spin, A, Top, N_Side, Map, Work, St);
            Assert (St.Kind = Ok, "synthesis of the band-limited map");
            Sd.Spin_Analysis (Spin, Map, N_Side, Top, B, Work, St);
            Assert (St.Kind = Ok, "analysis runs");
            Plain := Error_Of (B, A);
            Assert (Plain < 0.1, "the plain error is small");
            Delta_B := B;
            Sd.Spin_Analysis_Refined
              (Spin, Map, N_Side, Top, 3, B, Resid, Delta_B, Work, St);
            Assert (St.Kind = Ok, "refined analysis runs");
            Refined := Error_Of (B, A);
            Assert (Refined < Plain, "refinement reduces the error");
            Sd.Spin_Analysis_Refined
              (Spin,
               Map,
               N_Side,
               Top,
               3,
               B,
               Resid (0 .. 4),
               Delta_B,
               Work,
               St);
            Assert (Name_Of (St) = "residual", "residual length");
         end;
      end loop;
   end Check_Analysis;

   --  The examples of the Rust docs: spin 0, top 1, n_side 1.
   procedure Check_Examples (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Pi_Root  : constant Long_Float := 1.7724538509055159;
      Out2     : Sd.Real_Array (0 .. 1);
      A        : Sd.Complex_Array (0 .. 3) := [others => (0.0, 0.0)];
      Map      : Sd.Complex_Array (0 .. 11) := [others => (0.0, 0.0)];
      Back     : Sd.Complex_Array (0 .. 3) := [others => (0.0, 0.0)];
      Work     : Sd.Real_Array (0 .. 7);
      Var      : Sd.Variance_Array (0 .. 11);
      St       : Error;
      Pixels   : Natural;
      Index    : Natural;
      Single   : Ss.Complex_Array (0 .. 11) := [others => (0.0, 0.0)];
      Single_A : constant Ss.Complex_Array (0 .. 3) :=
        [1 => (3.5449077, 0.0), others => (0.0, 0.0)];
      Single_W : Ss.Real_Array (0 .. 7);
   begin
      Sd.Spin_Column (0, 0, 0.0, Out2, St);
      Assert
        (St.Kind = Ok and then abs (Out2 (0) - 0.28209479177387814) < 1.0e-15,
         "spin_column example");
      Sd.Equal_Area_Pixels (2, Pixels, St);
      Assert (St.Kind = Ok and then Pixels = 48, "equal_area_pixels example");
      Sd.Equal_Area_Pixels (4097, Pixels, St);
      Assert (Name_Of (St) = "n_side", "equal_area_pixels error");
      Sd.Spin_Coefficient_Index (1, 0, 0, Index, St);
      Assert (St.Kind = Ok and then Index = 1, "coefficient index example");
      A (1).Re := 2.0 * Pi_Root;
      Sd.Spin_Synthesis (0, A, 1, 1, Map, Work, St);
      Assert
        (St.Kind = Ok
         and then abs (Map (0).Re - 1.0) < 1.0e-12
         and then abs Map (0).Im < 1.0e-12,
         "spin_synthesis example");
      Sd.Spin_Analysis (0, Map, 1, 1, Back, Work, St);
      Assert
        (St.Kind = Ok and then abs (Back (1).Re - 2.0 * Pi_Root) < 1.0e-12,
         "spin_analysis example");
      Sd.Spin_Synthesis_U (0, A, [0.0], 1, 1, Map, Var, Work, St);
      Assert (St.Kind = Ok and then Var (0).Re = 0.0, "synthesis_u example");
      --  The Float transform runs and agrees with Long_Float.
      Ss.Spin_Synthesis (0, Single_A, 1, 1, Single, Single_W, St);
      Assert
        (St.Kind = Ok and then abs (Single (0).Re - 1.0) < 1.0e-5,
         "Float transform");
   end Check_Examples;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht spin");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Replay'Access, "Fixture replay, both types");
      Register_Routine (T, Check_Rings'Access, "Rings have equal areas");
      Register_Routine
        (T, Check_Column_Value'Access, "Column agrees with value");
      Register_Routine
        (T, Check_Input_Errors'Access, "Errors name the argument");
      Register_Routine
        (T, Check_Transforms'Access, "Uncertainty forms keep the bits");
      Register_Routine
        (T, Check_Analysis'Access, "Refinement reduces the error");
      Register_Routine (T, Check_Examples'Access, "Doc examples");
   end Register_Tests;

end Spin_Tests;
