with AUnit;
with AUnit.Test_Cases;

--  Replay of tests/data/mach_drive.tsv and tests/data/mach_fracture.tsv, and
--  one invalid input for each function of the modules drive and fracture.
package Drive_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String;

end Drive_Tests;
