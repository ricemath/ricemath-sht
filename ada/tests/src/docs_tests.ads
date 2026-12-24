with AUnit;
with AUnit.Test_Cases;

--  The tests of docs/ada.md and ada/alire.toml: the example equals the
--  example program, each public subprogram has a section, and the Alire
--  file has the fields that the index shows.

package Docs_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Test_Case);

end Docs_Tests;
