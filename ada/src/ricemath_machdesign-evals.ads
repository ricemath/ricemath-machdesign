--  The value and the exact partial derivatives of the functions of the
--  spring, bolt and stress modules. The forms with a standard deviation
--  (package Forms) are built on these.
with Ricemath_Machdesign.Uncertain; use Ricemath_Machdesign.Uncertain;

package Ricemath_Machdesign.Evals is

   function Helical_Spring_Direct_Shear_Factor (V : Vector) return Eval;  --  c
   function Helical_Spring_Stress (V : Vector) return Eval;  --  force, d_mean, d
   function Helical_Spring_Stress_K (V : Vector) return Eval;
   --  force, d_mean, d, k
   function Helical_Spring_Rate (V : Vector) return Eval;  --  g, d, d_mean, na

   function Bolt_Stiffness (V : Vector) return Eval;  --  ad, at, e, l_t, l_d
   function Bolt_Torque (V : Vector) return Eval;  --  k, d, force

   function Octahedral_Shear_Stress (V : Vector) return Eval;  --  s1, s2, s3
   function Von_Mises_Stress (V : Vector) return Eval;  --  xx, yy, zz, xy, yz, zx
   function Tresca_Stress (V : Vector) return Eval;  --  s1, s2, s3
   function Von_Mises_Safety_Factor (V : Vector) return Eval;  --  tensor, sy
   function Tresca_Safety_Factor (V : Vector) return Eval;  --  s1, s2, s3, sy
   function Max_Normal_Stress_Safety_Factor (V : Vector) return Eval;
   --  s1, s3, sut, suc
   function Coulomb_Mohr_Safety_Factor (V : Vector) return Eval;
   function Modified_Mohr_Safety_Factor (V : Vector) return Eval;

   --  fatigue module
   function Modified_Goodman (V : Vector) return Eval;  --  sa, sm, se, sut
   function Soderberg (V : Vector) return Eval;  --  sa, sm, se, sy
   function Gerber (V : Vector) return Eval;  --  sa, sm, se, sut
   function Elliptic (V : Vector) return Eval;  --  sa, sm, se, sy
   function Langer_First_Cycle (V : Vector) return Eval;  --  sa, sm, sy
   function Surface_Factor (V : Vector) return Eval;  --  sut, a, b
   function Basquin_Strength (V : Vector) return Eval;  --  cycles, sut, se, f
   function Basquin_Cycles (V : Vector) return Eval;  --  sa, sut, se, f

   --  fracture module
   function Fatigue_Notch_Factor (V : Vector) return Eval;  --  kt, q
   function Notch_Sensitivity_Peterson (V : Vector) return Eval;  --  r, a
   function Notch_Sensitivity_Neuber (V : Vector) return Eval;  --  r, rho
   function Mode_I_Stress_Intensity (V : Vector) return Eval;  --  sigma, a, y
   function Critical_Crack_Length (V : Vector) return Eval;  --  kic, sigma, y
   function Paris_C_To_SI (V : Vector) return Eval;  --  c, m
   function Paris_Cycles (V : Vector) return Eval;
   --  a0, af, delta_sigma, y, c, m
   function Sines_Criterion (V : Vector) return Eval;
   --  tau_oct_a, sigma_h_mean, alpha, beta
   function Crossland_Criterion (V : Vector) return Eval;
   --  sqrt_j2_a, sigma_h_max, alpha, beta
   function Sines_Beta (V : Vector) return Eval;  --  f
   function Crossland_Alpha (V : Vector) return Eval;  --  t, f

end Ricemath_Machdesign.Evals;
