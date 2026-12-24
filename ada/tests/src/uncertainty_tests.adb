with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Float_Ops;
with Ricemath_Sht.Uncertainty;

package body Uncertainty_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;

   package Ud is new Ricemath_Sht.Uncertainty (Long_Float);
   package Us is new Ricemath_Sht.Uncertainty (Float);
   package Ops is new Ricemath_Sht.Float_Ops (Long_Float);

   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when others        => "none");

   --  The replay: 1e-14 (1 + |expected|) for Long_Float, as the Rust
   --  replay. For Float the bound is 64 epsilon (1 + |expected|); the
   --  fixture inputs are exact in Float.
   generic
      with package S is new Ricemath_Sht.Uncertainty (<>);
      Factor : Long_Float;
   procedure Replay_For;

   procedure Replay_For is
      Rows : constant Replay.Rows_Result := Replay.Rows ("polar");
      St   : Error;
   begin
      Assert (Rows.Ok, "polar rows");
      Assert (Natural (Rows.Items.Length) = 12, "12 polar rows");
      for Row of Rows.Items loop
         declare
            V        : array (1 .. 5) of Long_Float;
            Good     : Boolean;
            Want     : constant Fixture_Reader.Field_Vectors.Vector :=
              Replay.Items (Row.Value.Element (1), Good);
            P        : S.G.Polar;
            Value    : S.G.Complex;
            Variance : S.G.Complex_Variance;
         begin
            for I in V'Range loop
               V (I) := Fixture_Reader.Parse (Row.Args.Element (I)).Value;
            end loop;
            Assert (Good and then Natural (Want.Length) = 4, "len");
            Value.Re := S.Real (V (1));
            Value.Im := S.Real (V (2));
            Variance.Re := S.Real (V (3));
            Variance.Im := S.Real (V (4));
            Variance.Covariance := S.Real (V (5));
            S.Polar (Value, Variance, P, St);
            Assert (St.Kind = Ok, "polar row");
            declare
               Got : constant array (1 .. 4) of Long_Float :=
                 [Long_Float (P.Amplitude),
                  Long_Float (P.Amplitude_Std_Dev),
                  Long_Float (P.Phase),
                  Long_Float (P.Phase_Std_Dev)];
            begin
               for I in Got'Range loop
                  declare
                     E : constant Long_Float :=
                       Fixture_Reader.Parse (Want.Element (I)).Value;
                  begin
                     Assert
                       (abs (Got (I) - E) <= Factor * (1.0 + abs E),
                        "polar value" & Natural'Image (I));
                  end;
               end loop;
            end;
         end;
      end loop;
   end Replay_For;

   procedure Replay_Double is new Replay_For (Ud, 1.0e-14);
   procedure Replay_Single is new Replay_For (Us, 64.0 * 1.2e-7);

   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Double;
      Replay_Single;
   end Check_Replay;

   --  Port of a_value_that_is_zero_within_its_uncertainty_is_an_error and
   --  the input rules of polar.
   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      One : constant Ud.G.Complex_Variance := (1.0, 1.0, 0.0);
      Bad : constant Ud.G.Complex_Variance := (-1.0, 1.0, 0.0);
      Nan : constant Long_Float := Ops.Not_A_Number;
      P   : Ud.G.Polar;
      St  : Error;
   begin
      Ud.Polar ((0.5, 0.5), One, P, St);
      Assert (Name_Of (St) = "value", "inside the uncertainty");
      Assert
        (Message (St) = "invalid input value: is zero within its uncertainty"
         or else Image (St.Reason) = "is zero within its uncertainty",
         "reason");
      Ud.Polar (Ud.G.Complex_Zero, Ud.G.Variance_Zero, P, St);
      Assert (Name_Of (St) = "value", "zero");
      Ud.Polar ((Nan, 0.0), One, P, St);
      Assert (Image (St.Reason) = "must be finite", "NaN value");
      Ud.Polar ((5.0, 0.0), Bad, P, St);
      Assert (Name_Of (St) = "variance", "negative variance");
      Ud.Polar ((5.0, 0.0), (1.0, 1.0, Nan), P, St);
      Assert (Name_Of (St) = "variance", "NaN covariance");
      Assert (P.Amplitude = 0.0, "result is zero on an error");
   end Check_Errors;

   --  Port of the example of polar in src/uncertainty.rs.
   procedure Check_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V  : constant Ud.G.Complex_Variance := (0.01, 0.01, 0.0);
      P  : Ud.G.Polar;
      St : Error;
   begin
      Ud.Polar ((3.0, 4.0), V, P, St);
      Assert (St.Kind = Ok, "example");
      Assert (P.Amplitude = 5.0, "amplitude");
      Assert (abs (P.Amplitude_Std_Dev - 0.1) < 1.0e-15, "uncertainty");
      Ud.Polar ((0.01, 0.0), V, P, St);
      Assert (St.Kind = Invalid_Input, "zero within its uncertainty");
   end Check_Example;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht uncertainty");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Replay'Access, "Fixture replay, both types");
      Register_Routine (T, Check_Errors'Access, "Errors name the argument");
      Register_Routine (T, Check_Example'Access, "The example of polar");
   end Register_Tests;

end Uncertainty_Tests;
