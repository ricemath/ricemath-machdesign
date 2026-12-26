--  Helical spring formulas. SI units (m, N, Pa).
package Ricemath_Machdesign.Spring is

   type End_Type is (Plain, Plain_Ground, Squared, Squared_Ground);
   type End_Hold is (Both_Held, One_Free);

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

   function Helical_Spring_Active_Coils
     (End_Kind : End_Type; Nt : Long_Float) return Result;
   --  Na = Nt - 0, 1, 2, 2 for the four end types. Na above 0.

   function Helical_Spring_Solid_Length
     (End_Kind : End_Type; D, Nt : Long_Float) return Result;
   --  Ls = d (Nt + 1) for plain and squared ends, d Nt for ground ends, in m.

   function Helical_Spring_Surge_Frequency
     (Hold : End_Hold; G, D, D_Mean, Na, Rho : Long_Float) return Result;
   --  f = sqrt (k / m) / 2 for both ends held, / 4 for one end free, in Hz.
   --  m = pi^2 d^2 D_mean Na rho / 4 is the mass of the wire.

end Ricemath_Machdesign.Spring;
