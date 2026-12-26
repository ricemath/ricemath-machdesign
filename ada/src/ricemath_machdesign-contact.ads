--  Hertz contact of two bodies. SI units (m, N, Pa).
package Ricemath_Machdesign.Contact is

   type Diameter is record
      Flat  : Boolean := True;       --  True: a flat surface (no curvature)
      Value : Long_Float := 0.0;     --  m; negative for a concave surface
   end record;

   Flat_Surface : constant Diameter := (Flat => True, Value => 0.0);

   function Curved (Value : Long_Float) return Diameter is
     (Flat => False, Value => Value);

   type Sphere_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      A        : Long_Float := 0.0;  --  radius of the contact circle, m
      P_Max    : Long_Float := 0.0;  --  peak pressure, Pa
      Approach : Long_Float := 0.0;  --  approach of the centres, m
   end record;

   type Cylinder_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      B        : Long_Float := 0.0;  --  half width of the contact strip, m
      P_Max    : Long_Float := 0.0;  --  peak pressure, Pa
   end record;

   function Hertz_Sphere_Contact
     (Force, E1, Nu1 : Long_Float; D1 : Diameter;
      E2, Nu2        : Long_Float; D2 : Diameter) return Sphere_Result;
   --  a = (3 F u / (8 w))^(1/3), p_max = 3 F / (2 pi a^2), approach = 2 a^2 w
   --  with u = (1 - nu1^2)/E1 + (1 - nu2^2)/E2 and w = 1/d1 + 1/d2.

   function Hertz_Cylinder_Contact
     (Force, E1, Nu1 : Long_Float; D1 : Diameter;
      E2, Nu2        : Long_Float; D2 : Diameter;
      Length         : Long_Float) return Cylinder_Result;
   --  b = sqrt (2 F u / (pi L w)), p_max = 2 F / (pi b L).

end Ricemath_Machdesign.Contact;
