with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Machdesign.Joint is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Long_Float (Ada.Numerics.Pi);

   type Values is array (Positive range <>) of Long_Float;

   --  The I-th name of a list of names between commas.
   function Nth (List : String; I : Positive) return String is
      First : Positive := List'First;
      Count : Positive := 1;
   begin
      for K in List'Range loop
         if List (K) = ',' then
            if Count = I then
               return List (First .. K - 1);
            end if;
            Count := Count + 1;
            First := K + 1;
         end if;
      end loop;
      return List (First .. List'Last);
   end Nth;

   --  The checks of the Rust function chk: in order, a value must be finite;
   --  the rule 1 asks for 0 or more, the rule 2 asks for more than 0, the rule
   --  0 has no range.
   function Chk (V : Values; Names_List, Rules : String) return Result is
   begin
      for I in V'Range loop
         if not Is_Finite (V (I)) then
            return Make_Error (Not_Finite, Nth (Names_List, I));
         end if;
         if (Rules (Rules'First + I - V'First) = '1' and then V (I) < 0.0)
           or else (Rules (Rules'First + I - V'First) = '2'
                    and then V (I) <= 0.0)
         then
            return Make_Error (Out_Of_Range, Nth (Names_List, I));
         end if;
      end loop;
      return Make_Ok (0.0);
   end Chk;

   function Ln (X : Long_Float) return Long_Float is (Fn.Log (X));

   -- ------------------------------------------------------------ curved beams

   function Curved_Beam_Stress
     (Moment, Force, Area, R_C, E, R_I, R_O : Long_Float)
      return Curved_Beam_Stress_Result
   is
      Bad : constant Result :=
        Chk ([Moment, Force, Area, R_C, E, R_I, R_O],
             "moment,force,area,r_c,e,r_i,r_o", "0022222");
      function Fail (R : Result) return Curved_Beam_Stress_Result is
        (Status => R.Status, Argument => R.Argument, Reason => R.Reason,
         others => 0.0);
      Rn : Long_Float;
   begin
      if Bad.Status /= Ok then
         return Fail (Bad);
      end if;
      if R_I >= R_O then
         return Fail (Make_Error (Out_Of_Range, "r_o"));
      end if;
      if E >= R_C or else R_C - E <= R_I or else R_C - E >= R_O then
         return Fail (Make_Error (Out_Of_Range, "e"));
      end if;
      Rn := R_C - E;
      return (Status => Ok,
              Inner  => Moment * (Rn - R_I) / (Area * E * R_I) + Force / Area,
              Outer  => Moment * (Rn - R_O) / (Area * E * R_O) + Force / Area,
              others => <>);
   end Curved_Beam_Stress;

   function Neutral_Radius_Rectangle (R_I, H : Long_Float) return Result is
      Bad : constant Result := Chk ([R_I, H], "r_i,h", "22");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return Make_Ok (H / Ln ((R_I + H) / R_I));
   end Neutral_Radius_Rectangle;

   function Neutral_Radius_Circle (R_C, Radius : Long_Float) return Result is
      Bad : constant Result := Chk ([R_C, Radius], "r_c,radius", "22");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      if Radius >= R_C then
         return Make_Error (Out_Of_Range, "radius");
      end if;
      return Make_Ok ((R_C + Fn.Sqrt (R_C * R_C - Radius * Radius)) / 2.0);
   end Neutral_Radius_Circle;

   function Neutral_Radius_Trapezoid
     (R_I, H, B_I, B_O : Long_Float) return Result
   is
      Bad : constant Result :=
        Chk ([R_I, H, B_I, B_O], "r_i,h,b_i,b_o", "2211");
      S, Area, Integral : Long_Float;
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      if B_I + B_O <= 0.0 then
         return Make_Error (Out_Of_Range, "b_i");
      end if;
      S := (B_O - B_I) / H;
      Area := H * (B_I + B_O) / 2.0;
      Integral := (B_I - S * R_I) * Ln ((R_I + H) / R_I) + S * H;
      return Make_Ok (Area / Integral);
   end Neutral_Radius_Trapezoid;

   function Neutral_Radius_T_Section
     (R_I, Flange_Width, Flange_Thickness, Web_Thickness, Web_Height
      : Long_Float) return Result
   is
      Bad : constant Result :=
        Chk ([R_I, Flange_Width, Flange_Thickness, Web_Thickness, Web_Height],
             "r_i,flange_width,flange_thickness,web_thickness,web_height",
             "22222");
      R1, Area, Integral : Long_Float;
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      R1 := R_I + Flange_Thickness;
      Area := Flange_Width * Flange_Thickness + Web_Thickness * Web_Height;
      Integral := Flange_Width * Ln (R1 / R_I)
        + Web_Thickness * Ln ((R1 + Web_Height) / R1);
      return Make_Ok (Area / Integral);
   end Neutral_Radius_T_Section;

   function Curved_Beam_Eccentricity_Rectangle (R_I, H : Long_Float)
      return Result
   is
      Series_Terms : constant := 24;
      Series_Limit : constant Long_Float := 0.3;  --  series or closed form
      Bad : constant Result := Chk ([R_I, H], "r_i,h", "22");
      Rc, T, T2, Power, W : Long_Float;
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      Rc := R_I + H / 2.0;
      T := H / (2.0 * Rc);
      if T < Series_Limit then
         --  e = r_c (atanh t - t) / atanh t, with atanh t - t = t^3/3 + ...
         T2 := T * T;
         Power := T * T2;
         W := 0.0;
         for K in 1 .. Series_Terms loop
            W := W + Power / Long_Float (2 * K + 1);
            Power := Power * T2;
         end loop;
         return Make_Ok (Rc * W / (T + W));
      end if;
      return Make_Ok (Rc - H / Ln ((R_I + H) / R_I));
   end Curved_Beam_Eccentricity_Rectangle;

   function Curved_Beam_Eccentricity_Circle (R_C, Radius : Long_Float)
      return Result
   is
      Bad : constant Result := Chk ([R_C, Radius], "r_c,radius", "22");
      S   : Long_Float;
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      if Radius >= R_C then
         return Make_Error (Out_Of_Range, "radius");
      end if;
      S := Fn.Sqrt (R_C * R_C - Radius * Radius);
      return Make_Ok (Radius * Radius / (2.0 * (R_C + S)));
   end Curved_Beam_Eccentricity_Circle;

   -- ------------------------------------------------------------ press fits

   Fit_Names : constant String := "delta,r,r_i,r_o,e_i,nu_i,e_o,nu_o";

   function Fit_Check
     (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O : Long_Float) return Result
   is
      Bad : constant Result :=
        Chk ([Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O], Fit_Names,
             "22120202");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      if R_I >= R then
         return Make_Error (Out_Of_Range, "r_i");
      end if;
      if R_O <= R then
         return Make_Error (Out_Of_Range, "r_o");
      end if;
      if Nu_I <= -1.0 or else Nu_I > 0.5 then
         return Make_Error (Out_Of_Range, "nu_i");
      end if;
      if Nu_O <= -1.0 or else Nu_O > 0.5 then
         return Make_Error (Out_Of_Range, "nu_o");
      end if;
      return Make_Ok (0.0);
   end Fit_Check;

   function Pressure_Of
     (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O : Long_Float)
      return Long_Float
   is
      R2  : constant Long_Float := R * R;
      Ri2 : constant Long_Float := R_I * R_I;
      Ro2 : constant Long_Float := R_O * R_O;
      Hub   : constant Long_Float := ((Ro2 + R2) / (Ro2 - R2) + Nu_O) / E_O;
      Shaft : constant Long_Float := ((R2 + Ri2) / (R2 - Ri2) - Nu_I) / E_I;
   begin
      return Interf / (R * (Hub + Shaft));
   end Pressure_Of;

   function Interference_Fit_Pressure
     (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O : Long_Float) return Result
   is
      Bad : constant Result :=
        Fit_Check (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return Make_Ok (Pressure_Of (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O));
   end Interference_Fit_Pressure;

   function Interference_Fit_Stresses
     (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O : Long_Float)
      return Fit_Stresses_Result
   is
      Bad : constant Result :=
        Fit_Check (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O);
      P, R2, Ri2, Ro2, Sh_C, Sh_B : Long_Float;
   begin
      if Bad.Status /= Ok then
         return (Status => Bad.Status, Argument => Bad.Argument,
                 Reason => Bad.Reason, others => 0.0);
      end if;
      P := Pressure_Of (Interf, R, R_I, R_O, E_I, Nu_I, E_O, Nu_O);
      R2 := R * R;
      Ri2 := R_I * R_I;
      Ro2 := R_O * R_O;
      Sh_C := 0.0 - P * (R2 + Ri2) / (R2 - Ri2);
      Sh_B := 0.0 - 2.0 * P * R2 / (R2 - Ri2);
      if R_I = 0.0 then
         Sh_B := Sh_C;
      end if;
      return (Status             => Ok,
              Pressure           => P,
              Hub_Contact_Hoop   => P * (Ro2 + R2) / (Ro2 - R2),
              Hub_Outer_Hoop     => 2.0 * P * R2 / (Ro2 - R2),
              Shaft_Contact_Hoop => Sh_C,
              Shaft_Bore_Hoop    => Sh_B,
              others             => <>);
   end Interference_Fit_Stresses;

   function Interference_Fit_Capacity
     (Pressure, Mu, R, Length : Long_Float) return Fit_Capacity_Result
   is
      Bad  : constant Result :=
        Chk ([Pressure, Mu, R, Length], "pressure,mu,r,length", "2122");
      Base : Long_Float;
   begin
      if Bad.Status /= Ok then
         return (Status => Bad.Status, Argument => Bad.Argument,
                 Reason => Bad.Reason, others => 0.0);
      end if;
      Base := 2.0 * Pi * Mu * Pressure * R * Length;
      return (Status => Ok, Axial_Force => Base, Torque => Base * R,
              others => <>);
   end Interference_Fit_Capacity;

   -- ------------------------------------------------------------ fillet welds

   function Fillet_Weld_Group_Stress
     (Welds   : Weld_Array;
      Force   : Vector_3;
      Moment  : Vector_2;
      Torsion : Long_Float) return Weld_Group_Result
   is
      function Fail (R : Result) return Weld_Group_Result is
        (Status => R.Status, Argument => R.Argument, Reason => R.Reason,
         others => <>);
      Bad : Result;
      K   : constant Long_Float := 1.0 / Fn.Sqrt (2.0);
      A, Sx, Sy, Len, Ar, Cx, Cy : Long_Float := 0.0;
      Ixx, Iyy, Ixy, J, Det, Guard : Long_Float := 0.0;
      Ca, Cb, Dx, Dy, Mx, My : Long_Float := 0.0;
      Bending : Boolean;
      Best    : Long_Float := -1.0;
      Best_X, Best_Y : Long_Float := 0.0;
      Best_I  : Natural := 0;
   begin
      if Welds'Length = 0 then
         return Fail (Make_Error (Out_Of_Range, "welds"));
      end if;
      Bad := Chk ([Force (1), Force (2), Force (3)], "fx,fy,fz", "000");
      if Bad.Status /= Ok then
         return Fail (Bad);
      end if;
      Bad := Chk ([Moment (1), Moment (2)], "mx,my", "00");
      if Bad.Status /= Ok then
         return Fail (Bad);
      end if;
      Bad := Chk ([Torsion], "torsion", "0");
      if Bad.Status /= Ok then
         return Fail (Bad);
      end if;
      for W of Welds loop
         Bad := Chk ([W.X1, W.Y1, W.X2, W.Y2], "x1,y1,x2,y2", "0000");
         if Bad.Status /= Ok then
            return Fail (Bad);
         end if;
         Bad := Chk ([W.Leg], "leg", "2");
         if Bad.Status /= Ok then
            return Fail (Bad);
         end if;
         Len := Fn.Sqrt ((W.X2 - W.X1) ** 2 + (W.Y2 - W.Y1) ** 2);
         if Len <= 0.0 then
            return Fail (Make_Error (Out_Of_Range, "length"));
         end if;
         Ar := W.Leg * K * Len;
         A := A + Ar;
         Sx := Sx + Ar * (W.X1 + W.X2) / 2.0;
         Sy := Sy + Ar * (W.Y1 + W.Y2) / 2.0;
      end loop;
      Cx := Sx / A;
      Cy := Sy / A;
      for W of Welds loop
         Dx := W.X2 - W.X1;
         Dy := W.Y2 - W.Y1;
         Ar := W.Leg * K * Fn.Sqrt (Dx * Dx + Dy * Dy);
         Mx := (W.X1 + W.X2) / 2.0 - Cx;
         My := (W.Y1 + W.Y2) / 2.0 - Cy;
         Ixx := Ixx + Ar * (My * My + Dy * Dy / 12.0);
         Iyy := Iyy + Ar * (Mx * Mx + Dx * Dx / 12.0);
         Ixy := Ixy + Ar * (Mx * My + Dx * Dy / 12.0);
      end loop;
      J := Ixx + Iyy;
      Det := Ixx * Iyy - Ixy * Ixy;
      Bending := Moment (1) /= 0.0 or else Moment (2) /= 0.0;
      Guard := 1.0e-12 * Ixx * Iyy;  --  welds on one line
      if Bending and then Det <= Guard then
         return Fail (Make_Error (Out_Of_Range, "moment"));
      end if;
      if Bending then
         Ca := (-Ixy * Moment (1) - Ixx * Moment (2)) / Det;
         Cb := (Ixy * Moment (2) + Iyy * Moment (1)) / Det;
      end if;
      for I in Welds'Range loop
         for End_Point in 1 .. 2 loop
            declare
               X : constant Long_Float :=
                 (if End_Point = 1 then Welds (I).X1 else Welds (I).X2);
               Y : constant Long_Float :=
                 (if End_Point = 1 then Welds (I).Y1 else Welds (I).Y2);
               Px : constant Long_Float := X - Cx;
               Py : constant Long_Float := Y - Cy;
               Tx : constant Long_Float := Force (1) / A - Torsion * Py / J;
               Ty : constant Long_Float := Force (2) / A + Torsion * Px / J;
               Tz : constant Long_Float :=
                 Force (3) / A + Ca * Px + Cb * Py;
               S  : constant Long_Float := Fn.Sqrt (Tx * Tx + Ty * Ty + Tz * Tz);
            begin
               if S > Best then
                  Best := S;
                  Best_X := X;
                  Best_Y := Y;
                  Best_I := I - Welds'First + 1;
               end if;
            end;
         end loop;
      end loop;
      if not Is_Finite (Best) then
         return Fail (Make_Error (Not_Finite, "result"));
      end if;
      return (Status => Ok, Centroid_X => Cx, Centroid_Y => Cy, Area => A,
              I_Xx => Ixx, I_Yy => Iyy, I_Xy => Ixy, Max_Stress => Best,
              Point_X => Best_X, Point_Y => Best_Y, Weld_Index => Best_I,
              others => <>);
   end Fillet_Weld_Group_Stress;

   -- ------------------------------------------------------------ power screws

   function Screw_Check
     (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D : Long_Float)
      return Result
   is
      Bad : constant Result :=
        Chk ([Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D],
             "force,d,lead,mu,alpha,collar_mu,collar_d", "2221111");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      if Alpha >= Pi / 2.0 then
         return Make_Error (Out_Of_Range, "alpha");
      end if;
      return Make_Ok (0.0);
   end Screw_Check;

   function Power_Screw_Raise_Torque
     (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D : Long_Float)
      return Result
   is
      Bad : constant Result :=
        Screw_Check (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D);
      S, Den : Long_Float;
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      S := 1.0 / Fn.Cos (Alpha);
      Den := Pi * D - Mu * Lead * S;
      if Den <= 0.0 then
         return Make_Error (Out_Of_Range, "mu");
      end if;
      return Make_Ok
        (Force * D / 2.0 * (Lead + Pi * Mu * D * S) / Den
         + Force * Collar_Mu * Collar_D / 2.0);
   end Power_Screw_Raise_Torque;

   function Power_Screw_Lower_Torque
     (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D : Long_Float)
      return Result
   is
      Bad : constant Result :=
        Screw_Check (Force, D, Lead, Mu, Alpha, Collar_Mu, Collar_D);
      S, Den : Long_Float;
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      S := 1.0 / Fn.Cos (Alpha);
      Den := Pi * D + Mu * Lead * S;
      return Make_Ok
        (Force * D / 2.0 * (Pi * Mu * D * S - Lead) / Den
         + Force * Collar_Mu * Collar_D / 2.0);
   end Power_Screw_Lower_Torque;

   function Power_Screw_Efficiency (Force, Lead, Torque : Long_Float)
      return Result
   is
      Bad : constant Result :=
        Chk ([Force, Lead, Torque], "force,lead,torque", "222");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return Make_Ok (Force * Lead / (2.0 * Pi * Torque));
   end Power_Screw_Efficiency;

   function Power_Screw_Self_Locking (D, Lead, Mu, Alpha : Long_Float)
      return Lock_Result
   is
      Bad : constant Result := Screw_Check (1.0, D, Lead, Mu, Alpha, 0.0, 0.0);
   begin
      if Bad.Status /= Ok then
         return (Status => Bad.Status, Argument => Bad.Argument,
                 Reason => Bad.Reason, Locked => False);
      end if;
      return (Status => Ok, Locked => Pi * Mu * D / Fn.Cos (Alpha) >= Lead,
              others => <>);
   end Power_Screw_Self_Locking;

   -- ------------------------------------------------------------ clutches

   function Clutch_Check (Faces, Mu, Force, R_I, R_O : Long_Float)
      return Result
   is
      Bad : constant Result :=
        Chk ([Faces, Mu, Force, R_I, R_O], "faces,mu,force,r_i,r_o", "21212");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      if R_I > R_O then
         return Make_Error (Out_Of_Range, "r_i");
      end if;
      return Make_Ok (0.0);
   end Clutch_Check;

   function Clutch_Torque_Uniform_Wear
     (Faces, Mu, Force, R_I, R_O : Long_Float) return Result
   is
      Bad : constant Result := Clutch_Check (Faces, Mu, Force, R_I, R_O);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return Make_Ok (Faces * Mu * Force * (R_I + R_O) / 2.0);
   end Clutch_Torque_Uniform_Wear;

   function Clutch_Torque_Uniform_Pressure
     (Faces, Mu, Force, R_I, R_O : Long_Float) return Result
   is
      Bad   : constant Result := Clutch_Check (Faces, Mu, Force, R_I, R_O);
      Shape : Long_Float;
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      Shape := (R_O * R_O + R_O * R_I + R_I * R_I) / (R_O + R_I);
      return Make_Ok (2.0 / 3.0 * Faces * Mu * Force * Shape);
   end Clutch_Torque_Uniform_Pressure;

end Ricemath_Machdesign.Joint;
