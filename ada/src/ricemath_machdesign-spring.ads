--  Helical spring formulas. SI units (m, N, Pa).
package Ricemath_Machdesign.Spring is

   function Helical_Spring_Direct_Shear_Factor (C : Long_Float) return Result;
   --  Ks = (2 C + 1) / (2 C). C above 0.

   function Helical_Spring_Stress
     (Force, D_Mean, D : Long_Float) return Result;
   --  tau = Ks 8 F D_mean / (pi d^3), in Pa.

   function Helical_Spring_Stress_K
     (Force, D_Mean, D, K : Long_Float) return Result;
   --  tau = K 8 F D_mean / (pi d^3), in Pa.

   function Helical_Spring_Rate
     (G, D, D_Mean, Na : Long_Float) return Result;
   --  k = d^4 G / (8 D_mean^3 Na), in N/m.

end Ricemath_Machdesign.Spring;
