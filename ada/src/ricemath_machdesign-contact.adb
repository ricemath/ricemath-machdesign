with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Machdesign.Contact is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Long_Float (Ada.Numerics.Pi);

   type Pair is record
      Failure : Result := Make_Ok (0.0);
      U, W    : Long_Float := 0.0;
   end record;

   function Inverse (D : Diameter) return Long_Float is
     (if D.Flat then 0.0 else 1.0 / D.Value);

   --  Checks of the shared inputs, in the order of the Rust code.
   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "one flat list of input checks; each branch is a single test");
   function Make_Pair
     (Force, E1, Nu1 : Long_Float; D1 : Diameter;
      E2, Nu2        : Long_Float; D2 : Diameter) return Pair
   is
      function Bad (S : Status_Kind; Arg : String) return Pair is
        (Failure => Make_Error (S, Arg), others => 0.0);
      Q : Pair;
   begin
      if not Is_Finite (Force) then
         return Bad (Not_Finite, "force");
      elsif not Is_Finite (E1) then
         return Bad (Not_Finite, "e1");
      elsif not Is_Finite (Nu1) then
         return Bad (Not_Finite, "nu1");
      elsif (not D1.Flat and then D1.Value /= D1.Value)
        or else (not D2.Flat and then D2.Value /= D2.Value)
      then
         return Bad (Not_Finite, "d1");
      elsif not Is_Finite (E2) then
         return Bad (Not_Finite, "e2");
      elsif not Is_Finite (Nu2) then
         return Bad (Not_Finite, "nu2");
      end if;
      if not (Force > 0.0) then
         return Bad (Out_Of_Range, "force");
      elsif not (E1 > 0.0) then
         return Bad (Out_Of_Range, "e1");
      elsif not (E2 > 0.0) then
         return Bad (Out_Of_Range, "e2");
      elsif Nu1 <= -1.0 or else Nu1 > 0.5 then
         return Bad (Out_Of_Range, "nu1");
      elsif Nu2 <= -1.0 or else Nu2 > 0.5 then
         return Bad (Out_Of_Range, "nu2");
      end if;
      if not D1.Flat and then (D1.Value = 0.0 or else not Is_Finite (D1.Value))
      then
         return Bad (Out_Of_Range, "d1");
      elsif not D2.Flat
        and then (D2.Value = 0.0 or else not Is_Finite (D2.Value))
      then
         return Bad (Out_Of_Range, "d2");
      end if;
      Q.U := (1.0 - Nu1 * Nu1) / E1 + (1.0 - Nu2 * Nu2) / E2;
      Q.W := Inverse (D1) + Inverse (D2);
      if Q.W <= 0.0 then
         return Bad (Out_Of_Range, "d1");
      end if;
      return Q;
   end Make_Pair;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Hertz_Sphere_Contact
     (Force, E1, Nu1 : Long_Float; D1 : Diameter;
      E2, Nu2        : Long_Float; D2 : Diameter) return Sphere_Result
   is
      Q : constant Pair := Make_Pair (Force, E1, Nu1, D1, E2, Nu2, D2);
   begin
      if Q.Failure.Status /= Ok then
         return (Status => Q.Failure.Status, Argument => Q.Failure.Argument,
                 Reason => Q.Failure.Reason, others => 0.0);
      end if;
      declare
         A  : constant Long_Float :=
           Fn."**" (3.0 * Force * Q.U / (8.0 * Q.W), 1.0 / 3.0);
         P  : constant Long_Float := 3.0 * Force / (2.0 * Pi * A * A);
         Ap : constant Long_Float := 2.0 * A * A * Q.W;
      begin
         if not (Is_Finite (A) and then Is_Finite (P) and then Is_Finite (Ap))
         then
            return (Status => Not_Finite,
                    Argument => Names.To_Bounded_String ("force"),
                    Reason => Names.Null_Bounded_String, others => 0.0);
         end if;
         return (Status => Ok, Argument => Names.Null_Bounded_String,
                 Reason => Names.Null_Bounded_String,
                 A => A, P_Max => P, Approach => Ap);
      end;
   end Hertz_Sphere_Contact;

   function Hertz_Cylinder_Contact
     (Force, E1, Nu1 : Long_Float; D1 : Diameter;
      E2, Nu2        : Long_Float; D2 : Diameter;
      Length         : Long_Float) return Cylinder_Result
   is
   begin
      if not (Length > 0.0) then
         return (Status => (if Is_Finite (Length) then Out_Of_Range
                            else Not_Finite),
                 Argument => Names.To_Bounded_String ("length"),
                 Reason => Names.Null_Bounded_String, others => 0.0);
      end if;
      declare
         Q : constant Pair := Make_Pair (Force, E1, Nu1, D1, E2, Nu2, D2);
      begin
         if Q.Failure.Status /= Ok then
            return (Status => Q.Failure.Status, Argument => Q.Failure.Argument,
                    Reason => Q.Failure.Reason, others => 0.0);
         end if;
         declare
            B : constant Long_Float :=
              Fn.Sqrt (2.0 * Force * Q.U / (Pi * Length * Q.W));
            P : constant Long_Float := 2.0 * Force / (Pi * B * Length);
         begin
            if not (Is_Finite (B) and then Is_Finite (P)) then
               return (Status => Not_Finite,
                       Argument => Names.To_Bounded_String ("force"),
                       Reason => Names.Null_Bounded_String, others => 0.0);
            end if;
            return (Status => Ok, Argument => Names.Null_Bounded_String,
                    Reason => Names.Null_Bounded_String, B => B, P_Max => P);
         end;
      end;
   end Hertz_Cylinder_Contact;

end Ricemath_Machdesign.Contact;
