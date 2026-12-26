with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Machdesign.Checks;
with Ricemath_Machdesign.Defaults;

package body Ricemath_Machdesign.Drive is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Long_Float (Ada.Numerics.Pi);

   function Ok_Check (R : Result) return Boolean is (R.Status = Ok);

   --  sqrt (c1 x1^2 + c2 x2^2); 0 when the sum is 0.
   function Root (C1, X1, C2, X2 : Long_Float) return Long_Float is
      R : constant Long_Float := C1 * X1 * X1 + C2 * X2 * X2;
   begin
      return (if R = 0.0 then 0.0 else Fn.Sqrt (R));
   end Root;

   function Goodman_Sum
     (Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs : Long_Float) return Long_Float is
     (Root (4.0, Kf * Ma, 3.0, Kfs * Ta) / Se
      + Root (4.0, Kf * Mm, 3.0, Kfs * Tm) / Sut);

   function Elliptic_Sum
     (Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs : Long_Float) return Long_Float is
     (Fn.Sqrt (4.0 * (Kf * Ma / Se) ** 2 + 3.0 * (Kfs * Ta / Se) ** 2
               + 4.0 * (Kf * Mm / Sy) ** 2 + 3.0 * (Kfs * Tm / Sy) ** 2));

   function Cube_Root (D3 : Long_Float) return Result is
   begin
      if D3 <= 0.0 then
         return Make_Error (Out_Of_Range, "loads");
      end if;
      return Make_Ok (Fn."**" (D3, 1.0 / 3.0));
   end Cube_Root;

   function Safety (D, S : Long_Float) return Result is
   begin
      if S <= 0.0 then
         return Make_Error (Out_Of_Range, "loads");
      end if;
      return Make_Ok (D * D * D * Pi / 16.0 / S);
   end Safety;

   function Shaft_Diameter_De_Goodman
     (Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs, N : Long_Float) return Result
   is
      C : constant Result := Checks.Check_List
        ([Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs, N],
         "ma,mm,ta,tm,se,sut,kf,kfs,n", 5);
   begin
      if not Ok_Check (C) then
         return C;
      end if;
      return Cube_Root
        (16.0 * N / Pi * Goodman_Sum (Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs));
   end Shaft_Diameter_De_Goodman;

   function Shaft_Diameter_De_Elliptic
     (Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs, N : Long_Float) return Result
   is
      C : constant Result := Checks.Check_List
        ([Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs, N],
         "ma,mm,ta,tm,se,sy,kf,kfs,n", 5);
   begin
      if not Ok_Check (C) then
         return C;
      end if;
      return Cube_Root
        (16.0 * N / Pi * Elliptic_Sum (Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs));
   end Shaft_Diameter_De_Elliptic;

   function Shaft_Safety_Factor_De_Goodman
     (D, Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs : Long_Float) return Result
   is
      C : constant Result := Checks.Check_List
        ([D, Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs],
         "d,ma,mm,ta,tm,se,sut,kf,kfs", 10);
      C0 : constant Result := Checks.Check_List ([D], "d");
      C1 : constant Result := Checks.Check_List
        ([Se, Sut, Kf, Kfs], "se,sut,kf,kfs");
   begin
      if not Ok_Check (C) then
         return C;
      elsif not Ok_Check (C0) then
         return C0;
      elsif not Ok_Check (C1) then
         return C1;
      end if;
      return Safety (D, Goodman_Sum (Ma, Mm, Ta, Tm, Se, Sut, Kf, Kfs));
   end Shaft_Safety_Factor_De_Goodman;

   function Shaft_Safety_Factor_De_Elliptic
     (D, Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs : Long_Float) return Result
   is
      C : constant Result := Checks.Check_List
        ([D, Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs],
         "d,ma,mm,ta,tm,se,sy,kf,kfs", 10);
      C0 : constant Result := Checks.Check_List ([D], "d");
      C1 : constant Result := Checks.Check_List
        ([Se, Sy, Kf, Kfs], "se,sy,kf,kfs");
   begin
      if not Ok_Check (C) then
         return C;
      elsif not Ok_Check (C0) then
         return C0;
      elsif not Ok_Check (C1) then
         return C1;
      end if;
      return Safety (D, Elliptic_Sum (Ma, Mm, Ta, Tm, Se, Sy, Kf, Kfs));
   end Shaft_Safety_Factor_De_Elliptic;

   function Gear_Tooth_Bending_Stress
     (Wt, B, M, Y, K : Long_Float) return Result
   is
      C : constant Result := Checks.Check_List
        ([Wt, B, M, Y, K], "wt,b,m,y,k", 1);
   begin
      if not Ok_Check (C) then
         return C;
      end if;
      return Make_Ok (K * Wt / (B * M * Y));
   end Gear_Tooth_Bending_Stress;

   function Gear_Tooth_Contact_Stress
     (Wt, B, D1, D2, Pressure_Angle, Ze, K : Long_Float) return Result
   is
      V : constant Checks.Values := [Wt, B, D1, D2, Pressure_Angle, Ze, K];
      C : constant Result := Checks.Check_List
        (V, "wt,b,d1,d2,pressure_angle,ze,k", 8);  --  finite only
      P : constant Result := Checks.Check_List
        ([Wt, B, D1], "wt,b,d1");
      Q : constant Result := Checks.Check_List ([Ze, K], "ze,k");
      Angle_Ok : constant Boolean :=
        Pressure_Angle > 0.0 and then Pressure_Angle < Pi / 2.0;
   begin
      if not Ok_Check (C) then
         return C;
      elsif not Ok_Check (P) then
         return P;
      elsif not Ok_Check (Q) then
         return Q;
      elsif D2 = 0.0 or else not Angle_Ok
        or else 1.0 / D1 + 1.0 / D2 <= 0.0
      then
         return Make_Error
           (Out_Of_Range, (if Angle_Ok then "d2" else "pressure_angle"));
      end if;
      declare
         Curv : constant Long_Float := 1.0 / D1 + 1.0 / D2;
         R    : constant Long_Float :=
           2.0 * K * Wt * Curv
           / (B * Fn.Sin (Pressure_Angle) * Fn.Cos (Pressure_Angle));
      begin
         return Make_Ok (Ze * Fn.Sqrt (R));
      end;
   end Gear_Tooth_Contact_Stress;

   function Elastic_Coefficient
     (E1, Nu1, E2, Nu2 : Long_Float) return Result
   is
      C : constant Result := Checks.Check_List
        ([E1, Nu1, E2, Nu2], "e1,nu1,e2,nu2", 5);
      P : constant Result := Checks.Check_List ([E1, E2], "e1,e2");
   begin
      if not Ok_Check (C) then
         return C;
      elsif not Ok_Check (P) then
         return P;
      elsif Nu1 <= -1.0 or else Nu1 > 0.5 then
         return Make_Error (Out_Of_Range, "nu1");
      elsif Nu2 <= -1.0 or else Nu2 > 0.5 then
         return Make_Error (Out_Of_Range, "nu2");
      end if;
      declare
         Sum : constant Long_Float :=
           (1.0 - Nu1 * Nu1) / E1 + (1.0 - Nu2 * Nu2) / E2;
      begin
         return Make_Ok (Fn.Sqrt (1.0 / (Pi * Sum)));
      end;
   end Elastic_Coefficient;

   function Bearing_Equivalent_Radial_Load
     (Fr, Fa, X, Y, V : Long_Float) return Equivalent_Load
   is
      C : constant Result := Checks.Check_List
        ([Fr, Fa, X, Y, V], "fr,fa,x,y,v", 5, 4, Positive_Only => False);
      P : constant Result := Checks.Check_List ([V], "v");
      R : Equivalent_Load;
      procedure Fail (E : Result) is
      begin
         R.Status := E.Status;
         R.Argument := E.Argument;
      end Fail;
   begin
      if not Ok_Check (C) then
         Fail (C);
         return R;
      end if;
      --  The checks of Fr, Fa, X and Y (not below 0) come first.
      declare
         Nonneg : constant Result := Checks.Check_List
           ([Fr, Fa, X, Y], "fr,fa,x,y", 1, 4, Positive_Only => False);
      begin
         if not Ok_Check (Nonneg) then
            Fail (Nonneg);
            return R;
         end if;
      end;
      if not Ok_Check (P) then
         Fail (P);
         return R;
      end if;
      declare
         Formula : constant Long_Float := X * V * Fr + Y * Fa;
         Floor   : constant Long_Float := V * Fr;
      begin
         R.Floored := Floor > Formula;
         R.Load := (if R.Floored then Floor else Formula);
      end;
      return R;
   end Bearing_Equivalent_Radial_Load;

   function Bearing_L10_Life (C10, P, Exponent : Long_Float) return Result is
      C : constant Result := Checks.Check_List
        ([C10, P, Exponent], "c10,p,exponent", 1);
   begin
      if not Ok_Check (C) then
         return C;
      end if;
      return Make_Ok (Fn."**" (C10 / P, Exponent));
   end Bearing_L10_Life;

   function Bearing_Exponent
     (Kind : Bearing_Kind; Setting : Long_Float) return Result
   is
      Key : constant String :=
        (if Kind = Ball then "bearing_exponent_ball"
         else "bearing_exponent_roller");
      Low  : constant Long_Float :=
        (if Kind = Ball then Defaults.Bearing_Exponent_Ball_Min
         else Defaults.Bearing_Exponent_Roller_Min);
      High : constant Long_Float :=
        (if Kind = Ball then Defaults.Bearing_Exponent_Ball_Max
         else Defaults.Bearing_Exponent_Roller_Max);
   begin
      if not (Is_Finite (Setting) and then Setting >= Low
              and then Setting <= High)
      then
         return Make_Error (Bad_Setting, Key);
      end if;
      return Make_Ok (Setting);
   end Bearing_Exponent;

   function Bearing_L10_Life_With
     (Kind : Bearing_Kind; Setting, C10, P : Long_Float) return Result
   is
      E : constant Result := Bearing_Exponent (Kind, Setting);
   begin
      if not Ok_Check (E) then
         return E;
      end if;
      return Bearing_L10_Life (C10, P, E.Value);
   end Bearing_L10_Life_With;

   function Bearing_L10_Hours
     (C10, P, Exponent, Speed : Long_Float) return Result
   is
      C : constant Result := Checks.Check_List
        ([C10, P, Exponent, Speed], "c10,p,exponent,speed", 1);
   begin
      if not Ok_Check (C) then
         return C;
      end if;
      return Make_Ok (Fn."**" (C10 / P, Exponent) * (2500.0 / 9.0) / Speed);
   end Bearing_L10_Hours;

   function Bearing_L10_Hours_With
     (Kind : Bearing_Kind; Setting, C10, P, Speed : Long_Float) return Result
   is
      E : constant Result := Bearing_Exponent (Kind, Setting);
   begin
      if not Ok_Check (E) then
         return E;
      end if;
      return Bearing_L10_Hours (C10, P, E.Value, Speed);
   end Bearing_L10_Hours_With;

   function Bearing_L10_Life_With
     (S : Settings.Settings_Record; Kind : Bearing_Kind; C10, P : Long_Float)
      return Result is
   begin
      return Bearing_L10_Life_With
        (Kind, Settings.Value (S, Exponent_Key (Kind)), C10, P);
   end Bearing_L10_Life_With;

   function Bearing_L10_Hours_With
     (S : Settings.Settings_Record; Kind : Bearing_Kind;
      C10, P, Speed : Long_Float) return Result is
   begin
      return Bearing_L10_Hours_With
        (Kind, Settings.Value (S, Exponent_Key (Kind)), C10, P, Speed);
   end Bearing_L10_Hours_With;

end Ricemath_Machdesign.Drive;
