--  Shafts, spur gears and rolling bearings. SI units (N m, N, Pa, m, rad, 1/s).
with Ricemath_Machdesign.Settings;

package Ricemath_Machdesign.Drive is

   type Bearing_Kind is (Ball, Roller);

   function Shaft_Diameter_De_Goodman
     (Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs, N : Long_Float) return Result;
   --  d^3 = (16 n / pi) (sqrt (4 (Kf Ma)^2 + 3 (Kfs Ta)^2) / Se
   --  + sqrt (4 (Kf Mm)^2 + 3 (Kfs Tm)^2) / Sut). Moments in N m, Se and Sut
   --  in Pa; Se, Sut, Kf, Kfs and N above 0. Result in m.

   function Shaft_Diameter_De_Elliptic
     (Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs, N : Long_Float) return Result;
   --  The same with the elliptic line and the yield strength Sy in Pa.

   function Shaft_Safety_Factor_De_Goodman
     (D, Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs : Long_Float) return Result;
   --  n = pi d^3 / (16 s), with s the sum of the diameter formula.

   function Shaft_Safety_Factor_De_Elliptic
     (D, Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs : Long_Float) return Result;

   function Gear_Tooth_Bending_Stress
     (Wt, B, M, Y, K : Long_Float) return Result;
   --  sigma = K Wt / (b m Y), in Pa. Wt in N, b and m in m.

   function Gear_Tooth_Contact_Stress
     (Wt, B, D1, D2, Pressure_Angle, Ze, K : Long_Float) return Result;
   --  sigma = Ze sqrt (2 K Wt (1/d1 + 1/d2) / (b sin phi cos phi)), in Pa.
   --  D2 may be negative (internal gear). Pressure_Angle in rad.

   function Elastic_Coefficient
     (E1, Nu1, E2, Nu2 : Long_Float) return Result;
   --  Ze = sqrt (1 / (pi ((1 - nu1^2)/E1 + (1 - nu2^2)/E2))), in sqrt (Pa).

   type Equivalent_Load is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      Load     : Long_Float := 0.0;   --  N
      Floored  : Boolean := False;    --  True when V Fr is the larger value
   end record;

   function Bearing_Equivalent_Radial_Load
     (Fr, Fa, X, Y, V : Long_Float) return Equivalent_Load;
   --  P = max (X V Fr + Y Fa, V Fr), in N. Fr, Fa, X, Y not below 0; V above 0.

   function Bearing_L10_Life (C10, P, Exponent : Long_Float) return Result;
   --  L10 = (C10 / P)^Exponent, in millions of revolutions.

   function Bearing_Exponent
     (Kind : Bearing_Kind; Setting : Long_Float) return Result;
   --  The load-life exponent of the settings (default 3 for a ball bearing,
   --  10/3 for a roller bearing). Bad_Setting outside 3 .. 4.

   function Bearing_L10_Life_With
     (Kind : Bearing_Kind; Setting, C10, P : Long_Float) return Result;
   --  L10 with the exponent of the setting.

   function Bearing_L10_Hours
     (C10, P, Exponent, Speed : Long_Float) return Result;
   --  L10 in hours. Speed in 1/s.

   function Bearing_L10_Hours_With
     (Kind : Bearing_Kind; Setting, C10, P, Speed : Long_Float)
      return Result;

   function Exponent_Key (Kind : Bearing_Kind) return String is
     (if Kind = Ball then "bearing_exponent_ball"
      else "bearing_exponent_roller");
   --  The key of the exponent of a bearing kind in the settings.

   function Bearing_L10_Life_With
     (S : Settings.Settings_Record; Kind : Bearing_Kind; C10, P : Long_Float)
      return Result;
   --  L10 with the exponent of the settings S for the kind.

   function Bearing_L10_Hours_With
     (S : Settings.Settings_Record; Kind : Bearing_Kind;
      C10, P, Speed : Long_Float) return Result;

end Ricemath_Machdesign.Drive;
