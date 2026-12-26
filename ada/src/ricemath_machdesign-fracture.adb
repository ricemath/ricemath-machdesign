with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Machdesign.Checks;

package body Ricemath_Machdesign.Fracture is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Long_Float (Ada.Numerics.Pi);

   function Good (R : Result) return Boolean is (R.Status = Ok);

   function Fatigue_Notch_Factor (Kt, Q : Long_Float) return Result is
      C : constant Result := Checks.Check_List ([Kt, Q], "kt,q", 3);
   begin
      if not Good (C) then
         return C;
      elsif Kt < 1.0 then
         return Make_Error (Out_Of_Range, "kt");
      elsif Q < 0.0 or else Q > 1.0 then
         return Make_Error (Out_Of_Range, "q");
      end if;
      return Make_Ok (1.0 + Q * (Kt - 1.0));
   end Fatigue_Notch_Factor;

   function Notch_Sensitivity_Peterson (R, A : Long_Float) return Result is
      C : constant Result := Checks.Check_List ([R, A], "r,a", 1, 1);
   begin
      if not Good (C) then
         return C;
      elsif A < 0.0 then
         return Make_Error (Out_Of_Range, "a");
      end if;
      return Make_Ok (1.0 / (1.0 + A / R));
   end Notch_Sensitivity_Peterson;

   function Notch_Sensitivity_Neuber (R, Rho : Long_Float) return Result is
      C : constant Result := Checks.Check_List ([R, Rho], "r,rho", 1, 1);
   begin
      if not Good (C) then
         return C;
      elsif Rho < 0.0 then
         return Make_Error (Out_Of_Range, "rho");
      end if;
      return Make_Ok
        (1.0 / (1.0 + (if Rho = 0.0 then 0.0 else Fn.Sqrt (Rho / R))));
   end Notch_Sensitivity_Neuber;

   function Mode_I_Stress_Intensity (Sigma, A, Y : Long_Float) return Result is
      C : constant Result := Checks.Check_List ([Sigma, A, Y], "sigma,a,y");
   begin
      if not Good (C) then
         return C;
      end if;
      return Make_Ok (Y * Sigma * Fn.Sqrt (Pi * A));
   end Mode_I_Stress_Intensity;

   function Critical_Crack_Length (Kic, Sigma, Y : Long_Float) return Result is
      C : constant Result := Checks.Check_List ([Kic, Sigma, Y], "kic,sigma,y");
   begin
      if not Good (C) then
         return C;
      end if;
      declare
         Q : constant Long_Float := Kic / (Y * Sigma);
      begin
         return Make_Ok (Q * Q / Pi);
      end;
   end Critical_Crack_Length;

   function Paris_C_To_SI (C, M : Long_Float) return Result is
      K : constant Result := Checks.Check_List ([C, M], "c,m", 1, 1);
   begin
      if not Good (K) then
         return K;
      end if;
      return Make_Ok (C * (1.0 / 1000.0) * Fn."**" (1.0 / 1_000_000.0, M));
   end Paris_C_To_SI;

   --  (exp (X) - 1) / X, stable near 0 (1 at 0).
   function Expm1_Over_X (X : Long_Float) return Long_Float is
   begin
      if X = 0.0 then
         return 1.0;
      elsif abs X < 0.5 then
         declare
            Sum  : Long_Float := 1.0;
            Term : Long_Float := 1.0;
         begin
            for K in 2 .. 30 loop
               Term := Term * X / Long_Float (K);
               Sum := Sum + Term;
            end loop;
            return Sum;
         end;
      end if;
      return (Fn.Exp (X) - 1.0) / X;
   end Expm1_Over_X;

   function Paris_Cycles
     (A0, Af, Delta_Sigma, Y, C, M : Long_Float) return Result
   is
      K : constant Result := Checks.Check_List
        ([A0, Af, Delta_Sigma, Y, C, M], "a0,af,delta_sigma,y,c,m", 1, 5);
   begin
      if not Good (K) then
         return K;
      elsif Af <= A0 then
         return Make_Error (Out_Of_Range, "af");
      end if;
      declare
         E   : constant Long_Float := 1.0 - M * 0.5;
         L   : constant Long_Float := Fn.Log (Af / A0);
         G   : constant Long_Float := Expm1_Over_X (E * L);
         Num : constant Long_Float := Fn."**" (A0, E) * L * G;
         Den : constant Long_Float :=
           C * Fn."**" (Y * Delta_Sigma, M) * Fn."**" (Pi, M * 0.5);
      begin
         return Make_Ok (Num / Den);
      end;
   end Paris_Cycles;

   type Rule_Point is record
      T, W : Long_Float;
   end record;
   type Rule_Array is array (1 .. 8) of Rule_Point;

   function Gauss_Legendre_8 return Rule_Array is
      N   : constant := 8;
      Nf  : constant Long_Float := Long_Float (N);
      Out_Rule : Rule_Array := [others => (0.0, 0.0)];
   begin
      for I in 0 .. N / 2 - 1 loop
         declare
            X  : Long_Float :=
              Fn.Cos (Pi * (Long_Float (I) + 0.75) / (Nf + 0.5));
            Dp : Long_Float := 1.0;
            P0, P1, P2, Dx : Long_Float;
         begin
            for Iter in 1 .. 50 loop
               P0 := 1.0;
               P1 := X;
               for K in 1 .. N - 1 loop
                  P2 := ((2.0 * Long_Float (K) + 1.0) * X * P1
                         - Long_Float (K) * P0) / (Long_Float (K) + 1.0);
                  P0 := P1;
                  P1 := P2;
               end loop;
               Dp := Nf * (X * P1 - P0) / (X * X - 1.0);
               Dx := P1 / Dp;
               X := X - Dx;
               exit when abs Dx < Long_Float'Model_Epsilon;
            end loop;
            declare
               W : constant Long_Float := 2.0 / ((1.0 - X * X) * Dp * Dp);
            begin
               Out_Rule (I + 1) := (-X, W);
               Out_Rule (N - I) := (X, W);
            end;
         end;
      end loop;
      return Out_Rule;
   end Gauss_Legendre_8;

   function Paris_Cycles_With_Geometry
     (A0, Af, Delta_Sigma, C, M : Long_Float;
      Use_Kic                   : Boolean;
      Kic                       : Long_Float;
      Intervals                 : Natural;
      Y                         : Geometry_Function) return Result
   is
      K : constant Result := Checks.Check_List
        ([A0, Af, Delta_Sigma, C, M], "a0,af,delta_sigma,c,m", 1, 4);
   begin
      if not Good (K) then
         return K;
      elsif Af <= A0 then
         return Make_Error (Out_Of_Range, "af");
      elsif Intervals = 0 then
         return Make_Error (Out_Of_Range, "intervals");
      elsif Y = null then
         return Make_Error (Out_Of_Range, "y");
      end if;
      if Use_Kic then
         if not Is_Finite (Kic) then
            return Make_Error (Not_Finite, "kic");
         elsif Kic <= 0.0 then
            return Make_Error (Out_Of_Range, "kic");
         end if;
         declare
            Yf : constant Long_Float := Y (Af);
         begin
            if not Is_Finite (Yf) then
               return Make_Error (Not_Finite, "y");
            elsif Yf * Delta_Sigma * Fn.Sqrt (Pi * Af) >= Kic then
               return Make_Error (Out_Of_Range, "af");
            end if;
         end;
      end if;
      declare
         U0    : constant Long_Float := Fn.Log (A0);
         H     : constant Long_Float :=
           (Fn.Log (Af) - U0) / Long_Float (Intervals);
         Rule  : constant Rule_Array := Gauss_Legendre_8;
         Total : Long_Float := 0.0;
      begin
         for J in 0 .. Intervals - 1 loop
            declare
               Mid : constant Long_Float := U0 + H * (Long_Float (J) + 0.5);
            begin
               for P of Rule loop
                  declare
                     A  : constant Long_Float := Fn.Exp (Mid + 0.5 * H * P.T);
                     Ya : constant Long_Float := Y (A);
                  begin
                     if not Is_Finite (Ya) then
                        return Make_Error (Not_Finite, "y");
                     elsif Ya <= 0.0 then
                        return Make_Error (Out_Of_Range, "y");
                     end if;
                     Total := Total + P.W * 0.5 * H * A
                       / (C * Fn."**" (Ya * Delta_Sigma, M)
                          * Fn."**" (Pi * A, M * 0.5));
                  end;
               end loop;
            end;
         end loop;
         return Checks.Finish (Total, "result");
      end;
   end Paris_Cycles_With_Geometry;

   function Criterion
     (V : Checks.Values; Names_Csv : String; First_Name : String;
      Factor : Long_Float) return Result
   is
      Fin : constant Result := Checks.Check_List (V, Names_Csv, 5);
   begin
      if not Good (Fin) then
         return Fin;
      elsif V (1) < 0.0 then
         return Make_Error (Out_Of_Range, First_Name);
      elsif not (V (4) > 0.0) then
         return Make_Error (Out_Of_Range, "beta");
      end if;
      declare
         D : constant Long_Float := V (1) + Factor * V (3) * V (2);
      begin
         if D <= 0.0 then
            return Make_Error (Out_Of_Range, "loads");
         end if;
         return Make_Ok (V (4) / D);
      end;
   end Criterion;

   function Sines_Criterion
     (Tau_Oct_A, Sigma_H_Mean, Alpha, Beta : Long_Float) return Result is
     (Criterion ([Tau_Oct_A, Sigma_H_Mean, Alpha, Beta],
                 "tau_oct_a,sigma_h_mean,alpha,beta", "tau_oct_a", 3.0));

   function Crossland_Criterion
     (Sqrt_J2_A, Sigma_H_Max, Alpha, Beta : Long_Float) return Result is
     (Criterion ([Sqrt_J2_A, Sigma_H_Max, Alpha, Beta],
                 "sqrt_j2_a,sigma_h_max,alpha,beta", "sqrt_j2_a", 1.0));

   function Sines_Beta (F : Long_Float) return Result is
      C : constant Result := Checks.Check_List ([F], "f");
   begin
      if not Good (C) then
         return C;
      end if;
      return Make_Ok (Fn.Sqrt (2.0) * F / 3.0);
   end Sines_Beta;

   function Crossland_Alpha (T, F : Long_Float) return Result is
      C : constant Result := Checks.Check_List ([T, F], "t,f");
   begin
      if not Good (C) then
         return C;
      end if;
      return Make_Ok ((T - F / Fn.Sqrt (3.0)) / (F / 3.0));
   end Crossland_Alpha;

end Ricemath_Machdesign.Fracture;
