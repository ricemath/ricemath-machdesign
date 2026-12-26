--  Machine design formulas. Every function gives a result record and
--  raises no exception for a bad input.
with Ada.Strings.Bounded;

package Ricemath_Machdesign is

   package Names is new Ada.Strings.Bounded.Generic_Bounded_Length (Max => 24);

   type Status_Kind is (Ok, Out_Of_Range, Not_Finite, Bad_Setting);
   --  Same order as the C status codes 0, 10, 11, 12.

   type Result is record
      Status   : Status_Kind := Ok;
      Value    : Long_Float := 0.0;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
   end record;

   function Succeeded (R : Result) return Boolean is (R.Status = Ok);

   function Make_Ok (Value : Long_Float) return Result;
   function Make_Error
     (Status : Status_Kind; Argument : String) return Result;

   function Is_Finite (X : Long_Float) return Boolean is
     (X = X and then abs X <= Long_Float'Last);

   function Message (R : Result) return String;
   --  Plain text of an error; empty for Ok.

end Ricemath_Machdesign;
