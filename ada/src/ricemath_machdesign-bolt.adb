with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Machdesign.Checks; use Ricemath_Machdesign.Checks;
with Ricemath_Machdesign.Defaults;

package body Ricemath_Machdesign.Bolt is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Long_Float (Ada.Numerics.Pi);

   N_Ad    : aliased constant String := "ad";
   N_At    : aliased constant String := "at";
   N_E     : aliased constant String := "e";
   N_L_T   : aliased constant String := "l_t";
   N_L_D   : aliased constant String := "l_d";
   N_Kb    : aliased constant String := "kb";
   N_Km    : aliased constant String := "km";
   N_Fi    : aliased constant String := "fi";
   N_P     : aliased constant String := "p";
   N_Sp    : aliased constant String := "sp";
   N_K     : aliased constant String := "k";
   N_D     : aliased constant String := "d";
   N_Force : aliased constant String := "force";

   function Bolt_Stiffness
     (Ad, A_T, E, L_T, L_D : Long_Float) return Result
   is
      Chk : constant Result :=
        Check ([Ad, A_T, E, L_T, L_D],
               [N_Ad'Access, N_At'Access, N_E'Access, N_L_T'Access,
                N_L_D'Access], 6);
   begin
      --  Positive_From 6 is past the last index: Check tests finiteness only.
      if Chk.Status /= Ok then
         return Chk;
      end if;
      if not (Ad > 0.0) then
         return Make_Error (Out_Of_Range, "ad");
      elsif not (A_T > 0.0) then
         return Make_Error (Out_Of_Range, "at");
      elsif not (E > 0.0) then
         return Make_Error (Out_Of_Range, "e");
      end if;
      if L_T < 0.0 or else L_D < 0.0 or else L_T + L_D <= 0.0 then
         return Make_Error (Out_Of_Range, "l_t");
      end if;
      return Finish (Ad * A_T * E / (Ad * L_T + A_T * L_D), "e");
   end Bolt_Stiffness;

   function Clamped_Member_Stiffness_With
     (Cone_Half_Angle : Long_Float;
      D, D_W          : Long_Float;
      Layers          : Layer_Array) return Result
   is
      N : constant Natural := Layers'Length;
   begin
      if not (Is_Finite (Cone_Half_Angle)
              and then Cone_Half_Angle >= Defaults.Cone_Half_Angle_Min
              and then Cone_Half_Angle <= Defaults.Cone_Half_Angle_Max)
      then
         return Make_Error (Bad_Setting, "cone_half_angle");
      end if;
      if N = 0 or else N > Max_Layers then
         return Make_Error (Out_Of_Range, "layers");
      end if;
      if not Is_Finite (D) then
         return Make_Error (Not_Finite, "d");
      end if;
      if not Is_Finite (D_W) then
         return Make_Error (Not_Finite, "d_w");
      end if;
      if not (D > 0.0) then
         return Make_Error (Out_Of_Range, "d");
      end if;
      if not (D_W > 0.0) or else D_W <= D then
         return Make_Error (Out_Of_Range, "d_w");
      end if;
      for L of Layers loop
         if not Is_Finite (L.Thickness) then
            return Make_Error (Not_Finite, "thickness");
         elsif not (L.Thickness > 0.0) then
            return Make_Error (Out_Of_Range, "thickness");
         elsif not Is_Finite (L.E) then
            return Make_Error (Not_Finite, "e");
         elsif not (L.E > 0.0) then
            return Make_Error (Out_Of_Range, "e");
         end if;
      end loop;

      declare
         Tn         : constant Long_Float := Fn.Tan (Cone_Half_Angle);
         Total      : Long_Float := 0.0;
         Compliance : Long_Float := 0.0;
         Z0         : Long_Float := 0.0;
         Z1         : Long_Float;

         --  Compliance of the part of one layer from depth Enter that is
         --  Th thick: a frustum of the pressure cone.
         procedure Add_Part (Enter, Th, E : Long_Float) is
            Big_D : constant Long_Float := D_W + 2.0 * Enter * Tn;
            X2    : constant Long_Float := 2.0 * Th * Tn + Big_D;
            Ratio : constant Long_Float :=
              ((X2 - D) * (Big_D + D)) / ((X2 + D) * (Big_D - D));
            K     : constant Long_Float :=
              Tn * Pi * E * D / Fn.Log (Ratio);
         begin
            Compliance := Compliance + 1.0 / K;
         end Add_Part;
      begin
         for L of Layers loop
            Total := Total + L.Thickness;
         end loop;
         declare
            Half : constant Long_Float := Total / 2.0;
         begin
            for L of Layers loop
               Z1 := Z0 + L.Thickness;
               --  Near side, from the top.
               if Z0 < Half then
                  Add_Part (Z0, Long_Float'Min (Z1, Half) - Z0, L.E);
               end if;
               --  Far side, mirrored.
               if Total - Z1 < Half then
                  Add_Part
                    (Total - Z1,
                     Long_Float'Min (Total - Z0, Half) - (Total - Z1), L.E);
               end if;
               Z0 := Z1;
            end loop;
         end;
         return Finish (1.0 / Compliance, "d");
      end;
   end Clamped_Member_Stiffness_With;

   function Clamped_Member_Stiffness
     (D, D_W : Long_Float; Layers : Layer_Array) return Result is
   begin
      return Clamped_Member_Stiffness_With
        (Defaults.Cone_Half_Angle_Default, D, D_W, Layers);
   end Clamped_Member_Stiffness;

   function Clamped_Member_Stiffness_With
     (S : Settings.Settings_Record;
      D, D_W : Long_Float;
      Layers : Layer_Array) return Result is
   begin
      if not Settings.Is_Valid (S) then
         return Make_Error (Bad_Setting, "settings");
      end if;
      return Clamped_Member_Stiffness_With
        (Settings.Value (S, "cone_half_angle"), D, D_W, Layers);
   end Clamped_Member_Stiffness_With;

   function Bolted_Joint
     (Kb, Km, Fi, P, A_T, Sp : Long_Float; N_Bolts : Natural)
      return Joint_Result
   is
      Chk : constant Result :=
        Check ([Kb, Km, Fi, P, A_T, Sp],
               [N_Kb'Access, N_Km'Access, N_Fi'Access, N_P'Access,
                N_At'Access, N_Sp'Access], 7);
      Out_R : Joint_Result;

      function Failed (R : Result) return Joint_Result is
        (Status => R.Status, Argument => R.Argument, Reason => R.Reason,
         others => 0.0);
   begin
      if Chk.Status /= Ok then
         return Failed (Chk);
      end if;
      if not (Kb > 0.0) then
         return Failed (Make_Error (Out_Of_Range, "kb"));
      elsif not (Km > 0.0) then
         return Failed (Make_Error (Out_Of_Range, "km"));
      elsif not (A_T > 0.0) then
         return Failed (Make_Error (Out_Of_Range, "at"));
      elsif not (Sp > 0.0) then
         return Failed (Make_Error (Out_Of_Range, "sp"));
      elsif Fi < 0.0 then
         return Failed (Make_Error (Out_Of_Range, "fi"));
      elsif P < 0.0 or else N_Bolts = 0 then
         return Failed (Make_Error (Out_Of_Range, "p"));
      end if;
      declare
         Pb   : constant Long_Float := P / Long_Float (N_Bolts);
         C    : constant Long_Float := Kb / (Kb + Km);
         Load : constant Long_Float := C * Pb + Fi;
      begin
         Out_R.C := C;
         Out_R.Separation_Factor := Fi / (Pb * (1.0 - C));
         Out_R.Bolt_Stress := Load / A_T;
         Out_R.Proof_Factor := Sp * A_T / Load;
         Out_R.Load_Factor := (Sp * A_T - Fi) / (C * Pb);
         if not (Is_Finite (Out_R.Separation_Factor)
                 and then Is_Finite (Out_R.Bolt_Stress)
                 and then Is_Finite (Out_R.Proof_Factor)
                 and then Is_Finite (Out_R.Load_Factor))
         then
            return Failed (Make_Error (Not_Finite, "p"));
         end if;
         return Out_R;
      end;
   end Bolted_Joint;

   function Bolt_Torque (K, D, Force : Long_Float) return Result is
      Chk : constant Result :=
        Check ([K, D, Force], [N_K'Access, N_D'Access, N_Force'Access], 1);
   begin
      if Chk.Status /= Ok then
         return Chk;
      end if;
      return Finish (K * D * Force, "k");
   end Bolt_Torque;

end Ricemath_Machdesign.Bolt;
