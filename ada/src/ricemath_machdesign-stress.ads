--  Stress analysis: plane transforms, Mohr circle, invariants, principal
--  stresses, equivalent stresses and static safety factors. SI units (Pa, rad).
--  A tension is positive.
package Ricemath_Machdesign.Stress is

   type Tensor is record
      XX, YY, ZZ : Long_Float := 0.0;  --  normal stresses, Pa
      XY, YZ, ZX : Long_Float := 0.0;  --  shear stresses, Pa
   end record;

   type Transform_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      Sigma_X  : Long_Float := 0.0;  --  normal stress on the turned x axis, Pa
      Sigma_Y  : Long_Float := 0.0;  --  normal stress on the turned y axis, Pa
      Tau      : Long_Float := 0.0;  --  shear stress on the turned axes, Pa
   end record;

   type Mohr_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      Centre   : Long_Float := 0.0;  --  (sx + sy) / 2, Pa
      Radius   : Long_Float := 0.0;  --  Pa
      Sigma_1  : Long_Float := 0.0;  --  larger principal stress, Pa
      Sigma_2  : Long_Float := 0.0;  --  smaller principal stress, Pa
      Tau_Max  : Long_Float := 0.0;  --  largest in-plane shear stress, Pa
      Theta_P  : Long_Float := 0.0;  --  angle to the axis of sigma_1, rad
   end record;

   type Invariants_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      I1       : Long_Float := 0.0;  --  Pa
      I2       : Long_Float := 0.0;  --  Pa^2
      I3       : Long_Float := 0.0;  --  Pa^3
   end record;

   type Principal_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      S1, S2, S3 : Long_Float := 0.0;  --  large to small, Pa
   end record;

   type Safety_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      No_Load  : Boolean := False;   --  the stress is 0: no limit
      Factor   : Long_Float := 0.0;  --  the safety factor when No_Load is False
   end record;

   function Stress_Transform_2d
     (Sigma_X, Sigma_Y, Tau_Xy, Theta : Long_Float) return Transform_Result;
   --  Stresses on axes turned by Theta (rad, counter-clockwise).

   function Mohr_Circle_2d
     (Sigma_X, Sigma_Y, Tau_Xy : Long_Float) return Mohr_Result;
   --  Centre, radius, principal stresses, tau_max and theta_p (0 at radius 0).

   function Stress_Invariants_3d (T : Tensor) return Invariants_Result;
   --  I1 = trace, I2 = sum of the principal minors, I3 = determinant.

   function Principal_Stresses_3d (T : Tensor) return Principal_Result;
   --  The three principal stresses from large to small (Jacobi rotations).

   function Octahedral_Shear_Stress (S1, S2, S3 : Long_Float) return Result;
   --  sqrt ((s1 - s2)^2 + (s2 - s3)^2 + (s3 - s1)^2) / 3, Pa.

   function Von_Mises_Stress (T : Tensor) return Result;
   --  Von Mises stress, Pa.

   function Tresca_Stress (S1, S2, S3 : Long_Float) return Result;
   --  Largest minus smallest principal stress, Pa; any order.

   function Von_Mises_Safety_Factor (T : Tensor; Sy : Long_Float)
     return Safety_Result;
   --  Sy / von Mises stress. A tensor of 0 gives No_Load.

   function Tresca_Safety_Factor (S1, S2, S3, Sy : Long_Float)
     return Safety_Result;
   --  Sy / (largest - smallest principal stress). All equal gives No_Load.

   function Max_Normal_Stress_Safety_Factor (S1, S3, Sut, Suc : Long_Float)
     return Safety_Result;
   --  The smaller of Sut/s1 (s1 > 0) and Suc/|s3| (s3 < 0).

   function Coulomb_Mohr_Safety_Factor (S1, S3, Sut, Suc : Long_Float)
     return Safety_Result;
   --  For s1 >= 0 >= s3: 1/n = s1/Sut - s3/Suc.

   function Modified_Mohr_Safety_Factor (S1, S3, Sut, Suc : Long_Float)
     return Safety_Result;
   --  The modified Mohr criterion in three parts.

end Ricemath_Machdesign.Stress;
