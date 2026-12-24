with AUnit;
with AUnit.Test_Cases;

--  The tests of Ricemath_Sht.Rotation: the replay of the fixture rows of
--  wigner_d, rotate and power_spectrum, and the ports of tests/rotation.rs.

package Rotation_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

end Rotation_Tests;
