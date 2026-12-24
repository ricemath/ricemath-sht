with AUnit;
with AUnit.Test_Cases;

--  The tests of Ricemath_Sht.Spin: the replay of the fixture rows of
--  spin_value and equal_area_rings, and the ports of tests/spin.rs.

package Spin_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

end Spin_Tests;
