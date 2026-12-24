with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Float_Ops;
with Ricemath_Sht.Legendre;

package body Legendre_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;

   package Ld is new Ricemath_Sht.Legendre (Long_Float);
   package Ls is new Ricemath_Sht.Legendre (Float);
   package Ops is new Ricemath_Sht.Float_Ops (Long_Float);

   function Arg (Row : Replay.Fixture_Row; I : Positive) return String
   is (Row.Args.Element (I));

   --  The name of the argument that an error names.
   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when others        => "none");

   --  The replay with the tolerance of the Rust replay: 32768 epsilon times
   --  the scale. A value below the smallest normal Float may be 0 in Float.
   generic
      with package S is new Ricemath_Sht.Legendre (<>);
   procedure Replay_For;

   procedure Replay_For is
      Eps   : constant Long_Float := Long_Float (S.Real'Epsilon);
      Cols  : constant Replay.Rows_Result := Replay.Rows ("legendre_column");
      Vals  : constant Replay.Rows_Result := Replay.Rows ("legendre_value");
      Floor : constant Long_Float :=
        (if Eps > 1.0e-10 then Long_Float (S.Real'Model_Small) else 0.0);
      St    : Error;
   begin
      Assert (Cols.Ok and Vals.Ok, "fixture rows of the legendre functions");
      Assert (Natural (Cols.Items.Length) = 20, "20 legendre_column rows");
      Assert (Natural (Vals.Items.Length) = 22, "22 legendre_value rows");
      for Row of Cols.Items loop
         declare
            M    : constant Natural := Natural'Value (Arg (Row, 1));
            Top  : constant Natural := Natural'Value (Arg (Row, 2));
            X    : constant S.Real :=
              S.Real (Fixture_Reader.Parse (Arg (Row, 3)).Value);
            Out_Items : S.Real_Array (0 .. Top - M) := [others => 0.0];
            Good : Boolean;
            Want : constant Fixture_Reader.Field_Vectors.Vector :=
              Replay.Items (Row.Value.Element (1), Good);
         begin
            Assert (Good and then Natural (Want.Length) = Top - M + 1, "len");
            S.Column (M, X, Out_Items, St);
            Assert (St.Kind = Ok, "legendre_column row");
            for I in Out_Items'Range loop
               Assert
                 (Replay.Within
                    (Long_Float (Out_Items (I)),
                     Fixture_Reader.Parse (Want.Element (I + 1)).Value,
                     32768.0 * Eps,
                     Replay.Scale_Of (Row)),
                  "column" & Natural'Image (M) & Natural'Image (I));
            end loop;
         end;
      end loop;
      for Row of Vals.Items loop
         declare
            M      : constant Natural := Natural'Value (Arg (Row, 1));
            Degree : constant Natural := Natural'Value (Arg (Row, 2));
            X      : constant S.Real :=
              S.Real (Fixture_Reader.Parse (Arg (Row, 3)).Value);
            Got    : S.Real;
            Want   : constant Long_Float :=
              Fixture_Reader.Parse (Row.Value.Element (1)).Value;
            Limit  : constant Long_Float :=
              Long_Float'Max
                (32768.0 * Eps * Replay.Scale_Of (Row), Floor);
         begin
            S.Value (M, Degree, X, Got, St);
            Assert (St.Kind = Ok, "legendre_value row");
            Assert
              (abs (Long_Float (Got) - Want) <= Limit,
               "value" & Natural'Image (M) & Natural'Image (Degree));
         end;
      end loop;
   end Replay_For;

   procedure Replay_Double is new Replay_For (Ld);
   procedure Replay_Single is new Replay_For (Ls);

   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Double;
      Replay_Single;
   end Check_Replay;

   --  Port of the_last_item_of_a_column_is_the_value.
   procedure Check_Last_Item (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Case_Row is record
         M, Degree : Natural;
         X         : Long_Float;
      end record;
      Cases : constant array (1 .. 3) of Case_Row :=
        [(3, 50, 0.3), (0, 700, -0.9), (200, 900, 0.1)];
      St    : Error;
   begin
      for C of Cases loop
         declare
            Items : Ld.Real_Array (0 .. C.Degree - C.M) := [others => 0.0];
            V     : Long_Float;
         begin
            Ld.Column (C.M, C.X, Items, St);
            Assert (St.Kind = Ok, "column");
            Ld.Value (C.M, C.Degree, C.X, V, St);
            Assert (St.Kind = Ok, "value");
            Assert (Items (Items'Last) = V, "last item is the value");
         end;
      end loop;
   end Check_Last_Item;

   --  Port of the_squares_sum_to_the_addition_theorem.
   procedure Check_Addition (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Four_Pi : constant Long_Float := 4.0 * 3.141592653589793;
      Degrees : constant array (1 .. 7) of Natural :=
        [0, 1, 7, 64, 300, 1000, 2500];
      Points  : constant array (1 .. 6) of Long_Float :=
        [0.0, 0.3, -0.77, 0.999, -1.0, 1.0];
      St      : Error;
      V       : Long_Float;
   begin
      for L of Degrees loop
         for X of Points loop
            Ld.Value (0, L, X, V, St);
            Assert (St.Kind = Ok, "value m = 0");
            declare
               Sum  : Long_Float := V ** 2;
               Want : constant Long_Float :=
                 Long_Float (2 * L + 1) / Four_Pi;
            begin
               for M in 1 .. L loop
                  Ld.Value (M, L, X, V, St);
                  Sum := Sum + 2.0 * V ** 2;
               end loop;
               Assert
                 (abs (Sum - Want) <= 1.0e-11 * Want,
                  "addition theorem" & Natural'Image (L));
            end;
         end loop;
      end loop;
   end Check_Addition;

   --  Port of a_value_below_the_range_is_zero.
   procedure Check_Below_Range (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      St : Error;
      V  : Long_Float;
   begin
      Ld.Value (4000, 4096, 0.0, V, St);
      Assert (St.Kind = Ok and then Ops.Is_Finite (V), "finite");
      Ld.Value (4000, 4000, 0.99, V, St);
      Assert (St.Kind = Ok and then V = 0.0, "below the range");
      Ld.Value (3, 3, 1.0, V, St);
      Assert (St.Kind = Ok and then V = 0.0, "pole");
   end Check_Below_Range;

   --  Port of input_rules.
   procedure Check_Input_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Ld.Real_Array;
      Nan   : constant Long_Float := Ops.Not_A_Number;
      Inf   : constant Long_Float := Ops.Infinity;
      Items : Ld.Real_Array (0 .. 3) := [others => 0.0];
      Empty : Ld.Real_Array (1 .. 0);
      St    : Error;
      V     : Long_Float;
   begin
      Ld.Column (0, 1.5, Items, St);
      Assert (Name_Of (St) = "cosine", "cosine 1.5");
      Ld.Column (0, Nan, Items, St);
      Assert (Name_Of (St) = "cosine", "cosine NaN");
      Ld.Column (0, Inf, Items, St);
      Assert (Name_Of (St) = "cosine", "cosine inf");
      Ld.Column (0, 0.5, Empty, St);
      Assert (Name_Of (St) = "out" and then St.Kind = Length, "empty out");
      Ld.Column (Natural'Last, 0.5, Items, St);
      Assert (Name_Of (St) = "m", "m too large");
      Ld.Column (16383, 0.5, Items, St);
      Assert (Name_Of (St) = "out", "out too long");
      Ld.Value (3, 2, 0.5, V, St);
      Assert (Name_Of (St) = "degree", "degree below m");
      Ld.Value (0, Natural'Last, 0.5, V, St);
      Assert (Name_Of (St) = "degree", "degree too large");
      Ld.Value (0, 4, Nan, V, St);
      Assert (Name_Of (St) = "x", "x NaN");
      Ld.Value (0, 4, -1.0001, V, St);
      Assert (Name_Of (St) = "x", "x below -1");
      Assert (Items = [0.0, 0.0, 0.0, 0.0], "out unchanged");
   end Check_Input_Rules;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht legendre");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Replay'Access, "Fixture replay, both types");
      Register_Routine
        (T, Check_Last_Item'Access, "Last item of a column is the value");
      Register_Routine
        (T, Check_Addition'Access, "Squares sum to the addition theorem");
      Register_Routine
        (T, Check_Below_Range'Access, "A value below the range is zero");
      Register_Routine
        (T, Check_Input_Rules'Access, "Errors name the argument");
   end Register_Tests;

end Legendre_Tests;
