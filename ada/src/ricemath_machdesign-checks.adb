package body Ricemath_Machdesign.Checks is

   function Check
     (V : Values; N : Name_List; Positive_From : Positive) return Result is
   begin
      for I in V'Range loop
         if not Is_Finite (V (I)) then
            return Make_Error (Not_Finite, N (I).all);
         end if;
      end loop;
      for I in Positive_From .. V'Last loop
         if not (V (I) > 0.0) then
            return Make_Error (Out_Of_Range, N (I).all);
         end if;
      end loop;
      return Make_Ok (0.0);
   end Check;

   function Finish (X : Long_Float; Arg : String) return Result is
   begin
      if Is_Finite (X) then
         return Make_Ok (X);
      end if;
      return Make_Error (Not_Finite, Arg);
   end Finish;

end Ricemath_Machdesign.Checks;
