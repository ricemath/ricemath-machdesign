with Batch_Tests;
with Spring_Tests;
with Coverage_Tests;
with Port_Tests;
with Drive_Tests;
with Joint_Tests;
with Stress_Tests;
with Fatigue_Tests;
with Settings_Tests;
with Uncertain_Tests;

package body Suite is
   Batch_Case : aliased Batch_Tests.Test_Case;
   Spring_Case   : aliased Spring_Tests.Test_Case;
   Coverage_Case : aliased Coverage_Tests.Test_Case;
   Port_Case     : aliased Port_Tests.Test_Case;
   Drive_Case    : aliased Drive_Tests.Test_Case;
   Joint_Case    : aliased Joint_Tests.Test_Case;
   Stress_Case   : aliased Stress_Tests.Test_Case;
   Fatigue_Case  : aliased Fatigue_Tests.Test_Case;
   Settings_Case : aliased Settings_Tests.Test_Case;
   Uncertain_Case : aliased Uncertain_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Batch_Case'Access);
      S.Add_Test (Spring_Case'Access);
      S.Add_Test (Port_Case'Access);
      S.Add_Test (Drive_Case'Access);
      S.Add_Test (Joint_Case'Access);
      S.Add_Test (Stress_Case'Access);
      S.Add_Test (Fatigue_Case'Access);
      S.Add_Test (Settings_Case'Access);
      S.Add_Test (Uncertain_Case'Access);
      S.Add_Test (Coverage_Case'Access);
      return S;
   end Suite;
end Suite;
