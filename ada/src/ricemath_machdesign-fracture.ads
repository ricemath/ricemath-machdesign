--  Notch factors, linear elastic crack growth and multiaxial fatigue
--  criteria. SI units (Pa, m, Pa sqrt (m), rad).
package Ricemath_Machdesign.Fracture is

   function Fatigue_Notch_Factor (Kt, Q : Long_Float) return Result;
   --  Kf = 1 + q (Kt - 1). Kt not below 1; q in 0 .. 1.

   function Notch_Sensitivity_Peterson (R, A : Long_Float) return Result;
   --  q = 1 / (1 + a / r). R is the notch radius above 0, A the material
   --  length (not below 0), both in m.

   function Notch_Sensitivity_Neuber (R, Rho : Long_Float) return Result;
   --  q = 1 / (1 + sqrt (rho / r)). Rho is the material length in m.

   function Mode_I_Stress_Intensity (Sigma, A, Y : Long_Float) return Result;
   --  K = Y sigma sqrt (pi a), in Pa sqrt (m).

   function Critical_Crack_Length (Kic, Sigma, Y : Long_Float) return Result;
   --  a_c = (Kic / (Y sigma))^2 / pi, in m.

   function Paris_C_To_SI (C, M : Long_Float) return Result;
   --  C in mm per cycle and MPa sqrt (m) to m per cycle and Pa sqrt (m):
   --  C 1e-3 (1e-6)^m.

   function Paris_Cycles
     (A0, Af, Delta_Sigma, Y, C, M : Long_Float) return Result;
   --  Cycles from the crack length A0 to Af (m) with the Paris law and a
   --  constant geometry factor Y. Af above A0.

   type Geometry_Function is access function (A : Long_Float) return Long_Float;

   function Paris_Cycles_With_Geometry
     (A0, Af, Delta_Sigma, C, M : Long_Float;
      Use_Kic                   : Boolean;
      Kic                       : Long_Float;
      Intervals                 : Natural;
      Y                         : Geometry_Function) return Result;
   --  The same with a geometry factor Y (a) that depends on the crack length.
   --  Gauss-Legendre of 8 points on each of Intervals parts of ln (a). When
   --  Use_Kic is True, Af must stay below the fracture toughness Kic.

   function Sines_Criterion
     (Tau_Oct_A, Sigma_H_Mean, Alpha, Beta : Long_Float) return Result;
   --  n = beta / (tau_oct_a + 3 alpha sigma_h_mean). The first value is not
   --  below 0, Beta is above 0.

   function Crossland_Criterion
     (Sqrt_J2_A, Sigma_H_Max, Alpha, Beta : Long_Float) return Result;
   --  n = beta / (sqrt_j2_a + alpha sigma_h_max).

   function Sines_Beta (F : Long_Float) return Result;
   --  beta = sqrt (2) f / 3 for the fully reversed bending limit F in Pa.

   function Crossland_Alpha (T, F : Long_Float) return Result;
   --  alpha = (t - f / sqrt (3)) / (f / 3), T the torsion and F the bending
   --  limit, both in Pa.

end Ricemath_Machdesign.Fracture;
