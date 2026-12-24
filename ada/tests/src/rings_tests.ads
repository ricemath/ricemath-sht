with AUnit;
with AUnit.Test_Cases;

--  The tests of Ricemath_Sht.Rings_Api and Ricemath_Sht.Quadrature: the
--  replay of the fixture rows of ring_weights and gauss_legendre_rings,
--  and the ports of tests/rings.rs and tests/quadrature.rs.

package Rings_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

end Rings_Tests;
