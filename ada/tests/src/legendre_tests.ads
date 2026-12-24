with AUnit;
with AUnit.Test_Cases;

--  The tests of Ricemath_Sht.Legendre: the replay of the fixture rows of
--  legendre_column and legendre_value, and the ports of tests/legendre.rs.

package Legendre_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

end Legendre_Tests;
