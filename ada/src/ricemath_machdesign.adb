package body Ricemath_Machdesign is

   function Make_Ok (Value : Long_Float) return Result is
   begin
      return (Status => Ok, Value => Value, others => <>);
   end Make_Ok;

   function Make_Error
     (Status : Status_Kind; Argument : String) return Result
   is
      Text : constant String :=
        (case Status is
            when Ok           => "",
            when Out_Of_Range => "is outside its range",
            when Not_Finite   => "is not finite",
            when Bad_Setting  => "is not a valid setting");
   begin
      return (Status   => Status,
              Value    => 0.0,
              Argument => Names.To_Bounded_String (Argument, Ada.Strings.Right),
              Reason   => Names.To_Bounded_String (Text, Ada.Strings.Right));
   end Make_Error;

   function Message (R : Result) return String is
   begin
      if R.Status = Ok then
         return "";
      end if;
      return "argument `" & Names.To_String (R.Argument) & "` "
        & Names.To_String (R.Reason);
   end Message;

end Ricemath_Machdesign;
