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

   function Name_At (Csv : String; K : Positive) return String is
      First : Positive := Csv'First;
      Count : Positive := 1;
   begin
      for I in Csv'Range loop
         if Csv (I) = ',' then
            if Count = K then
               return Csv (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Csv (First .. Csv'Last);
   end Name_At;

   function Check_List
     (V : Values; Names_Csv : String; From : Positive := 1;
      To : Natural := Natural'Last; Positive_Only : Boolean := True)
      return Result is
   begin
      for I in V'Range loop
         if not Is_Finite (V (I)) then
            return Make_Error (Not_Finite, Name_At (Names_Csv, I - V'First + 1));
         end if;
      end loop;
      for I in V'Range loop
         declare
            K : constant Positive := I - V'First + 1;
         begin
            if K >= From and then K <= To
              and then not (if Positive_Only then V (I) > 0.0 else V (I) >= 0.0)
            then
               return Make_Error (Out_Of_Range, Name_At (Names_Csv, K));
            end if;
         end;
      end loop;
      return Make_Ok (0.0);
   end Check_List;

   function Finish (X : Long_Float; Arg : String) return Result is
   begin
      if Is_Finite (X) then
         return Make_Ok (X);
      end if;
      return Make_Error (Not_Finite, Arg);
   end Finish;

end Ricemath_Machdesign.Checks;
