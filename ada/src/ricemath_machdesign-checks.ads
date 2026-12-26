--  Input checks that the modules share.
package Ricemath_Machdesign.Checks is

   type Values is array (Positive range <>) of Long_Float;
   type Name_List is array (Positive range <>) of access constant String;

   function Check
     (V : Values; N : Name_List; Positive_From : Positive) return Result;
   --  Ok when each value is finite and each value from index Positive_From is
   --  above 0. The first failure gives the status and the argument name.

   function Check_List
     (V : Values; Names_Csv : String; From : Positive := 1;
      To : Natural := Natural'Last; Positive_Only : Boolean := True)
      return Result;
   --  The names are separated by commas, one for each value. Each value is
   --  finite; then each value at the positions From .. To is above 0 (or, when
   --  Positive_Only is False, is not below 0). The first failure gives the
   --  status and the argument name.

   function Finish (X : Long_Float; Arg : String) return Result;
   --  Ok with X, or Not_Finite with the argument name.

end Ricemath_Machdesign.Checks;
