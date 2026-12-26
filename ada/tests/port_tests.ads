with AUnit.Test_Cases;

--  Replay of the reference rows and invalid inputs of the surge, contact and
--  bolt functions, and of the end-type functions of the spring module.
package Port_Tests is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String;
end Port_Tests;
