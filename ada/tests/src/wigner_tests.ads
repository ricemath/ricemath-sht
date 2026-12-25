with AUnit;
with AUnit.Test_Cases;

--  The tests of Ricemath_Sht.Wigner_3J: the replay of tests/fixtures/
--  wigner.tsv with the tolerance of tests/wigner3j.rs, and one invalid
--  input for each function.

package Wigner_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

end Wigner_Tests;
