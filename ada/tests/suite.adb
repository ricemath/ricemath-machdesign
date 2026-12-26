with Spring_Tests;
with Coverage_Tests;

package body Suite is
   Spring_Case   : aliased Spring_Tests.Test_Case;
   Coverage_Case : aliased Coverage_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Spring_Case'Access);
      S.Add_Test (Coverage_Case'Access);
      return S;
   end Suite;
end Suite;
