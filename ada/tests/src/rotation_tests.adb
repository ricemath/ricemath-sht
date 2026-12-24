with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Float_Ops;
with Ricemath_Sht.Rotation;

package body Rotation_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;

   package Rd is new Ricemath_Sht.Rotation (Long_Float);
   package Rs is new Ricemath_Sht.Rotation (Float);
   package Ops is new Ricemath_Sht.Float_Ops (Long_Float);

   function Arg (Row : Replay.Fixture_Row; I : Positive) return String
   is (Row.Args.Element (I));

   function Number (I : Natural) return Long_Float
   is (Long_Float (I));

   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length => Image (E.Length_Name),
         when others => "none");

   function Scratch_Size (Top : Natural) return Natural
   is ((2 * Top + 1) ** 2 + 2 * (Top + 1));

   --  The coefficients of the Rust tests: sin (i + 0.3) and cos (0.7 i).
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
   function Samples (Top : Natural) return S.Complex_Array;

   function Samples (Top : Natural) return S.Complex_Array is
      Result : S.Complex_Array (0 .. (Top + 1) * (Top + 2) / 2 - 1);
      Sn, Cs : Long_Float;
   begin
      for I in Result'Range loop
         Ops.Sin_Cos (Number (I) + 0.3, Sn, Cs);
         Result (I).Re := S.Real (Sn);
         Result (I).Im :=
           (if I <= Top then 0.0 else S.Real (Ops.Cos (Number (I) * 0.7)));
      end loop;
      return Result;
   end Samples;

   --  The replay with the tolerances of the Rust replay: 128 epsilon for
   --  wigner_d and 256 epsilon for rotate and power_spectrum.
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
   procedure Replay_For;

   procedure Replay_For is
      Eps : constant Long_Float := Long_Float (S.Real'Epsilon);
      St  : Error;

      procedure Compare
        (Row     : Replay.Fixture_Row;
         Got     : S.Real_Array;
         Factor  : Long_Float;
         Context : String)
      is
         Good : Boolean;
         Want : constant Fixture_Reader.Field_Vectors.Vector :=
           Replay.Items (Row.Value.Element (1), Good);
      begin
         Assert (Good and then Natural (Want.Length) = Got'Length, "len");
         for I in Got'Range loop
            Assert
              (Replay.Within
                 (Long_Float (Got (I)),
                  Fixture_Reader.Parse (Want.Element (I - Got'First + 1))
                    .Value,
                  Factor * Eps,
                  Replay.Scale_Of (Row)),
               Context & Natural'Image (I));
         end loop;
      end Compare;

      procedure Flat_Of
        (Row : Replay.Fixture_Row; Index : Positive; A : out S.Complex_Array)
      is
         Good : Boolean;
         Flat : constant Fixture_Reader.Field_Vectors.Vector :=
           Replay.Items (Arg (Row, Index), Good);
      begin
         Assert (Good and then Natural (Flat.Length) = 2 * A'Length, "args");
         for I in A'Range loop
            A (I) :=
              (Re =>
                 S.Real
                   (Fixture_Reader.Parse (Flat.Element (2 * I + 1)).Value),
               Im =>
                 S.Real
                   (Fixture_Reader.Parse (Flat.Element (2 * I + 2)).Value));
         end loop;
      end Flat_Of;

      function Real_Arg (Row : Replay.Fixture_Row; I : Positive) return S.Real
      is (S.Real (Fixture_Reader.Parse (Arg (Row, I)).Value));

      Winners : constant Replay.Rows_Result := Replay.Rows ("wigner_d");
      Spins   : constant Replay.Rows_Result := Replay.Rows ("rotate");
      Powers  : constant Replay.Rows_Result := Replay.Rows ("power_spectrum");
   begin
      Assert (Winners.Ok and Spins.Ok and Powers.Ok, "fixture rows");
      Assert (Natural (Winners.Items.Length) = 12, "12 wigner_d rows");
      Assert (Natural (Spins.Items.Length) = 2, "2 rotate rows");
      Assert (Natural (Powers.Items.Length) = 4, "4 power_spectrum rows");
      for Row of Winners.Items loop
         declare
            L   : constant Natural := Natural'Value (Arg (Row, 1));
            Out_Items : S.Real_Array (0 .. (2 * L + 1) ** 2 - 1) :=
              [others => 0.0];
         begin
            S.Wigner_D (L, Real_Arg (Row, 2), Out_Items, St);
            Assert (St.Kind = Ok, "wigner_d row");
            Compare (Row, Out_Items, 128.0, "wigner_d");
         end;
      end loop;
      for Row of Spins.Items loop
         declare
            Top     : constant Natural := Natural'Value (Arg (Row, 1));
            A       : S.Complex_Array (0 .. (Top + 1) * (Top + 2) / 2 - 1);
            Scratch : S.Real_Array (0 .. Scratch_Size (Top) - 1) :=
              [others => 0.0];
            Flat    : S.Real_Array (0 .. 2 * A'Length - 1);
         begin
            Flat_Of (Row, 5, A);
            S.Rotate
              (A,
               Top,
               Real_Arg (Row, 2),
               Real_Arg (Row, 3),
               Real_Arg (Row, 4),
               Scratch,
               St);
            Assert (St.Kind = Ok, "rotate row");
            for I in A'Range loop
               Flat (2 * I) := A (I).Re;
               Flat (2 * I + 1) := A (I).Im;
            end loop;
            Compare (Row, Flat, 256.0, "rotate");
         end;
      end loop;
      for Row of Powers.Items loop
         declare
            Top   : constant Natural := Natural'Value (Arg (Row, 1));
            A     : S.Complex_Array (0 .. (Top + 1) * (Top + 2) / 2 - 1);
            Items : S.Real_Array (0 .. Top) := [others => 0.0];
         begin
            Flat_Of (Row, 2, A);
            S.Power_Spectrum (A, Top, Items, St);
            Assert (St.Kind = Ok, "power_spectrum row");
            Compare (Row, Items, 256.0, "power_spectrum");
         end;
      end loop;
   end Replay_For;

   procedure Replay_Double is new Replay_For (Rd);
   procedure Replay_Single is new Replay_For (Rs);

   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Double;
      Replay_Single;
   end Check_Replay;

   --  Port of inverse_power_and_degree_locality.
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
   procedure Properties;

   procedure Properties is
      function Make is new Samples (S);
      Eps   : constant Long_Float := Long_Float (S.Real'Epsilon);
      Limit : constant Long_Float := 512.0 * Eps;
      Tops  : constant array (1 .. 5) of Natural := [0, 2, 7, 16, 32];
      St    : Error;
      Alpha : constant S.Real := 0.37;
      Beta  : constant S.Real := 1.19;
      Gamma : constant S.Real := -0.83;
   begin
      for Top in Tops loop
         declare
            Input   : constant S.Complex_Array := Make (Top);
            A       : S.Complex_Array := Input;
            Work    : S.Real_Array (0 .. Scratch_Size (Top) - 1) :=
              [others => 0.0];
            Before  : S.Real_Array (0 .. Top) := [others => 0.0];
            After   : S.Real_Array (0 .. Top) := [others => 0.0];
         begin
            S.Power_Spectrum (A, Top, Before, St);
            S.Rotate (A, Top, Alpha, Beta, Gamma, Work, St);
            Assert (St.Kind = Ok, "rotate");
            S.Power_Spectrum (A, Top, After, St);
            for I in 0 .. Top loop
               Assert
                 (abs (Long_Float (Before (I)) - Long_Float (After (I)))
                  < Limit,
                  "power is kept");
            end loop;
            S.Rotate (A, Top, -Gamma, -Beta, -Alpha, Work, St);
            for I in A'Range loop
               Assert
                 (abs (Long_Float (A (I).Re - Input (I).Re)) < Limit
                  and then abs (Long_Float (A (I).Im - Input (I).Im)) < Limit,
                  "inverse rotation");
            end loop;
            --  A degree cannot receive power from another degree.
            A := [others => G_Zero];
            A (Top).Re := 1.0;
            S.Rotate (A, Top, Alpha, Beta, Gamma, Work, St);
            S.Power_Spectrum (A, Top, After, St);
            for I in 0 .. Top - 1 loop
               Assert (After (I) = 0.0, "degree locality");
            end loop;
         end;
      end loop;
   end Properties;

   procedure Check_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      null;
   end Check_Properties;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht rotation");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Replay'Access, "Fixture replay, both types");
      Register_Routine (T, Check_Properties'Access, "Properties");
   end Register_Tests;

end Rotation_Tests;
