with AUnit;
with AUnit.Test_Cases;

--  The tests of Ricemath_Sht.Vector: the replay of tests/fixtures/
--  vector.tsv with the tolerance of tests/vector.rs, and one invalid
--  input for each function.

package Vector_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

end Vector_Tests;
