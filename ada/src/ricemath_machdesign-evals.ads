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

end Ricemath_Machdesign.Evals;
