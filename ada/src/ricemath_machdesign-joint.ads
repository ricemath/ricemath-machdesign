--  Curved beams, press fits, fillet weld groups, power screws and clutches.
--  SI units (m, N, N m, Pa, rad). No function here has a setting.
package Ricemath_Machdesign.Joint is

   --  Every result record below has Status, Argument and Reason as in
   --  Result. When Status is not Ok, the other fields are 0.

   type Curved_Beam_Stress_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      Inner    : Long_Float := 0.0;  --  stress at the inner fibre, Pa
      Outer    : Long_Float := 0.0;  --  stress at the outer fibre, Pa
   end record;

   type Fit_Stresses_Result is record
      Status              : Status_Kind := Ok;
      Argument            : Names.Bounded_String := Names.Null_Bounded_String;
      Reason              : Names.Bounded_String := Names.Null_Bounded_String;
      Pressure            : Long_Float := 0.0;  --  contact pressure, Pa
      Hub_Contact_Hoop    : Long_Float := 0.0;  --  Pa
      Hub_Outer_Hoop      : Long_Float := 0.0;  --  Pa
      Shaft_Contact_Hoop  : Long_Float := 0.0;  --  Pa
      Shaft_Bore_Hoop     : Long_Float := 0.0;  --  Pa
   end record;

   type Fit_Capacity_Result is record
      Status      : Status_Kind := Ok;
      Argument    : Names.Bounded_String := Names.Null_Bounded_String;
      Reason      : Names.Bounded_String := Names.Null_Bounded_String;
      Axial_Force : Long_Float := 0.0;  --  N
      Torque      : Long_Float := 0.0;  --  N m
   end record;

   type Weld is record
      X1, Y1, X2, Y2 : Long_Float := 0.0;  --  end points, m
      Leg            : Long_Float := 0.0;  --  leg size, m
   end record;
   type Vector_3 is array (1 .. 3) of Long_Float;
   type Vector_2 is array (1 .. 2) of Long_Float;
   type Weld_Array is array (Positive range <>) of Weld;

   type Weld_Group_Result is record
      Status     : Status_Kind := Ok;
      Argument   : Names.Bounded_String := Names.Null_Bounded_String;
      Reason     : Names.Bounded_String := Names.Null_Bounded_String;
      Centroid_X : Long_Float := 0.0;  --  m
      Centroid_Y : Long_Float := 0.0;  --  m
      Area       : Long_Float := 0.0;  --  throat area, m^2
      I_Xx       : Long_Float := 0.0;  --  m^3 (unit throat), about the centroid
      I_Yy       : Long_Float := 0.0;
      I_Xy       : Long_Float := 0.0;
      Max_Stress : Long_Float := 0.0;  --  Pa
      Point_X    : Long_Float := 0.0;  --  weld end with the largest stress
      Point_Y    : Long_Float := 0.0;
      Weld_Index : Natural := 0;       --  its weld, counted from 1
   end record;

   type Lock_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      Locked   : Boolean := False;
   end record;

   --  Curved beams (Winkler-Bach). Moment in N m, force in N, area in m^2,
   --  radii in m.

   function Curved_Beam_Stress
     (Moment, Force, Area, R_C, E, R_I, R_O : Long_Float)
      return Curved_Beam_Stress_Result;
   --  s = M (r_n - r) / (A e r) + F / A at r_i and r_o, with r_n = r_c - e.

   function Neutral_Radius_Rectangle (R_I, H : Long_Float) return Result;
   --  r_n = h / ln ((r_i + h) / r_i), in m.

   function Neutral_Radius_Circle (R_C, Radius : Long_Float) return Result;
   --  r_n = (r_c + sqrt (r_c^2 - R^2)) / 2, in m. Radius below r_c.

   function Neutral_Radius_Trapezoid
     (R_I, H, B_I, B_O : Long_Float) return Result;
   --  r_n = A / integral (b dr / r), in m. Widths B_I (inner) and B_O (outer)
   --  are not below 0 and not both 0.

   function Neutral_Radius_T_Section
     (R_I, Flange_Width, Flange_Thickness, Web_Thickness, Web_Height
      : Long_Float) return Result;
   --  r_n = A / integral (b dr / r), in m. The flange is at the inner side.

   function Curved_Beam_Eccentricity_Rectangle (R_I, H : Long_Float)
      return Result;
   --  e = r_c - r_n, in m, also for a large radius.

   function Curved_Beam_Eccentricity_Circle (R_C, Radius : Long_Float)
      return Result;
   --  e = R^2 / (2 (r_c + sqrt (r_c^2 - R^2))), in m.

   --  Press fits (thick cylinders). Interf is the diametral-radius
   --  interference in m, radii in m, moduli in Pa.

   function Interference_Fit_Pressure
     (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O : Long_Float) return Result;
   --  p = Interf / (r (hub + shaft)), in Pa. R_I (bore of a hollow shaft) may
   --  be 0.

   function Interference_Fit_Stresses
     (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O : Long_Float)
      return Fit_Stresses_Result;

   function Interference_Fit_Capacity
     (Pressure, Mu, R, Length : Long_Float) return Fit_Capacity_Result;
   --  F = 2 pi mu p r L in N, T = F r in N m.

   --  Fillet welds.

   function Fillet_Weld_Group_Stress
     (Welds   : Weld_Array;
      Force   : Vector_3;          --  Fx, Fy, Fz in N
      Moment  : Vector_2;          --  Mx, My in N m
      Torsion : Long_Float) return Weld_Group_Result;
   --  Largest resultant stress at a weld end, treating each weld as a line.

   --  Power screws. Force in N, diameters and lead in m, alpha in rad.

   function Power_Screw_Raise_Torque
     (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D : Long_Float)
      return Result;
   --  Torque to raise the load, in N m.

   function Power_Screw_Lower_Torque
     (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D : Long_Float)
      return Result;
   --  Torque to lower the load, in N m. Below 0 when the screw overhauls.

   function Power_Screw_Efficiency (Force, Lead, Torque : Long_Float)
      return Result;
   --  e = F lead / (2 pi T).

   function Power_Screw_Self_Locking (D, Lead, Mu, Alpha : Long_Float)
      return Lock_Result;
   --  Locked when pi mu d / cos alpha is not below the lead.

   --  Clutches. Faces is the number of friction faces.

   function Clutch_Torque_Uniform_Wear
     (Faces, Mu, Force, R_I, R_O : Long_Float) return Result;
   --  T = n mu F (r_i + r_o) / 2, in N m.

   function Clutch_Torque_Uniform_Pressure
     (Faces, Mu, Force, R_I, R_O : Long_Float) return Result;
   --  T = 2/3 n mu F (r_o^2 + r_o r_i + r_i^2) / (r_o + r_i), in N m.

end Ricemath_Machdesign.Joint;
