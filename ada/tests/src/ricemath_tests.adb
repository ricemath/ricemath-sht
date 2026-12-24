with Ada.Command_Line;
with AUnit.Assertions;
with Ricemath_Sht;
with Ricemath_Sht.Instances;

package body Ricemath_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;

   procedure Check_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  The gate passes the version of Cargo.toml as the first argument.
      Assert
        (Ada.Command_Line.Argument_Count = 1,
         "the gate gives the Cargo.toml version as an argument");
      Assert
        (Version = Ada.Command_Line.Argument (1),
         "Version equals the version of Cargo.toml");
   end Check_Version;

   procedure Check_Messages (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid_Input_Error ("nside", "must be positive"))
         = "nside: must be positive",
         "invalid input");
      Assert
        (Message (Length_Error ("alm", 10, 7)) = "alm: length 7, expected 10",
         "length");
      Assert
        (Message (Length_Error ("map", 0, 0)) = "map: length 0, expected 0",
         "length zero");
      Assert
        (Message (Overflow_Error ("spin_scratch_len"))
         = "spin_scratch_len: the value does not fit",
         "overflow");
      Assert (Message (Write_Error) = "the writer reported an error", "write");
   end Check_Messages;

   procedure Check_Text_Cut (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Long : constant String (1 .. 100) := [others => 'a'];
   begin
      Assert (Image (To_Text (Long))'Length = Max_Text, "cut to Max_Text");
      Assert (Image (To_Text ("")) = "", "empty text");
   end Check_Text_Cut;

   procedure Check_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Sht.Instances;
   begin
      Assert (Integer'Image (Max_Degree) = " 16384", "MAX_DEGREE");
      Assert
        (Single.Complex_Zero.Re = 0.0 and Single.Complex_Zero.Im = 0.0,
         "Float complex zero");
      Assert
        (Double.Complex_Zero.Re = 0.0 and Double.Complex_Zero.Im = 0.0,
         "Long_Float complex zero");
      Assert
        (Single.Variance_Zero.Covariance = 0.0
         and Single.Variance_Zero.Re = 0.0
         and Single.Variance_Zero.Im = 0.0,
         "Float variance zero");
      Assert
        (Double.Variance_Zero.Covariance = 0.0
         and Double.Variance_Zero.Re = 0.0
         and Double.Variance_Zero.Im = 0.0,
         "Long_Float variance zero");
   end Check_Constants;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht crate");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Check_Messages'Access, "Error texts equal Rust");
      Register_Routine (T, Check_Text_Cut'Access, "Text is cut");
      Register_Routine (T, Check_Constants'Access, "Constants, both types");
   end Register_Tests;

end Ricemath_Tests;
