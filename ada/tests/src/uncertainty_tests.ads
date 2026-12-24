with AUnit;
with AUnit.Test_Cases;

--  The tests of Ricemath_Sht.Uncertainty: the replay of the fixture rows of
--  polar, and the ports of tests/polar.rs.

package Uncertainty_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

end Uncertainty_Tests;
