with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Machdesign.Checks;

package body Ricemath_Machdesign.Evals is

   Pi : constant Long_Float := Long_Float (Ada.Numerics.Pi);

   function Sqrt (X : Long_Float) return Long_Float
     renames Ada.Numerics.Long_Elementary_Functions.Sqrt;

   N_C      : aliased constant String := "c";
   N_Force  : aliased constant String := "force";
   N_D_Mean : aliased constant String := "d_mean";
   N_D      : aliased constant String := "d";
   N_K      : aliased constant String := "k";
   N_G      : aliased constant String := "g";
   N_Na     : aliased constant String := "na";
   N_Ad     : aliased constant String := "ad";
   N_At     : aliased constant String := "at";
   N_E      : aliased constant String := "e";
   N_L_T    : aliased constant String := "l_t";
   N_L_D    : aliased constant String := "l_d";
   N_S1     : aliased constant String := "sigma_1";
   N_S2     : aliased constant String := "sigma_2";
   N_S3     : aliased constant String := "sigma_3";
   N_Sy     : aliased constant String := "sy";
   N_Sut    : aliased constant String := "sut";
   N_Suc    : aliased constant String := "suc";
   N_XX     : aliased constant String := "xx";
   N_YY     : aliased constant String := "yy";
   N_ZZ     : aliased constant String := "zz";
   N_XY     : aliased constant String := "xy";
   N_YZ     : aliased constant String := "yz";
   N_ZX     : aliased constant String := "zx";
   N_Pair_1 : aliased constant String := "s1";
   N_Pair_3 : aliased constant String := "s3";

   --  The checks of the plain call: each value finite, then the values from
   --  index From above 0. A wrong number of values is an error too.
   function Checked
     (V : Vector; N : Checks.Name_List; From : Positive) return Eval
   is
   begin
      if V'Length /= N'Length then
         return Failed (Make_Error (Out_Of_Range, "values"));
      end if;
      declare
         Chk : constant Result := Checks.Check (Checks.Values (V), N, From);
      begin
         if Chk.Status /= Ok then
            return Failed (Chk);
         end if;
      end;
      return (Count => V'Length, others => <>);
   end Checked;

   function Helical_Spring_Direct_Shear_Factor (V : Vector) return Eval is
      Bad : constant Eval := Checked (V, [N_C'Access], 1);
      C   : constant Dual := Var (1, V (V'First));
   begin
      if Bad.Status /= Ok or else Bad.Count /= 1 then
         return Bad;
      end if;
      return To_Eval ((K (2.0) * C + K (1.0)) / (K (2.0) * C), 1);
   end Helical_Spring_Direct_Shear_Factor;

   function Helical_Spring_Stress (V : Vector) return Eval is
      Bad : constant Eval :=
        Checked (V, [N_Force'Access, N_D_Mean'Access, N_D'Access], 2);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         F  : constant Dual := Var (1, V (V'First));
         Dm : constant Dual := Var (2, V (V'First + 1));
         D  : constant Dual := Var (3, V (V'First + 2));
         C  : constant Dual := Dm / D;
         Ks : constant Dual := (K (2.0) * C + K (1.0)) / (K (2.0) * C);
      begin
         return To_Eval (Ks * K (8.0) * F * Dm / (K (Pi) * D * D * D), 3);
      end;
   end Helical_Spring_Stress;

   function Helical_Spring_Stress_K (V : Vector) return Eval is
      Bad : constant Eval :=
        Checked (V, [N_Force'Access, N_D_Mean'Access, N_D'Access, N_K'Access], 2);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         F  : constant Dual := Var (1, V (V'First));
         Dm : constant Dual := Var (2, V (V'First + 1));
         D  : constant Dual := Var (3, V (V'First + 2));
         Kf : constant Dual := Var (4, V (V'First + 3));
      begin
         return To_Eval (Kf * K (8.0) * F * Dm / (K (Pi) * D * D * D), 4);
      end;
   end Helical_Spring_Stress_K;

   function Helical_Spring_Rate (V : Vector) return Eval is
      Bad : constant Eval :=
        Checked (V, [N_G'Access, N_D'Access, N_D_Mean'Access, N_Na'Access], 1);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         G  : constant Dual := Var (1, V (V'First));
         D  : constant Dual := Var (2, V (V'First + 1));
         Dm : constant Dual := Var (3, V (V'First + 2));
         Na : constant Dual := Var (4, V (V'First + 3));
      begin
         return To_Eval (D * D * D * D * G / (K (8.0) * Dm * Dm * Dm * Na), 4);
      end;
   end Helical_Spring_Rate;

   function Bolt_Stiffness (V : Vector) return Eval is
      Bad : constant Eval :=
        Checked (V, [N_Ad'Access, N_At'Access, N_E'Access, N_L_T'Access,
                     N_L_D'Access], 6);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         X : constant Vector (1 .. 5) := V;
      begin
         if not (X (1) > 0.0) then
            return Failed (Make_Error (Out_Of_Range, "ad"));
         elsif not (X (2) > 0.0) then
            return Failed (Make_Error (Out_Of_Range, "at"));
         elsif not (X (3) > 0.0) then
            return Failed (Make_Error (Out_Of_Range, "e"));
         elsif X (4) < 0.0 or else X (5) < 0.0 or else X (4) + X (5) <= 0.0 then
            return Failed (Make_Error (Out_Of_Range, "l_t"));
         end if;
         declare
            Ad : constant Dual := Var (1, X (1));
            A_T : constant Dual := Var (2, X (2));
            E  : constant Dual := Var (3, X (3));
            Lt : constant Dual := Var (4, X (4));
            Ld : constant Dual := Var (5, X (5));
         begin
            return To_Eval (Ad * A_T * E / (Ad * Lt + A_T * Ld), 5);
         end;
      end;
   end Bolt_Stiffness;

   function Bolt_Torque (V : Vector) return Eval is
      Bad : constant Eval :=
        Checked (V, [N_K'Access, N_D'Access, N_Force'Access], 1);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return To_Eval (Var (1, V (V'First)) * Var (2, V (V'First + 1))
                      * Var (3, V (V'First + 2)), 3);
   end Bolt_Torque;

   function Octahedral_Shear_Stress (V : Vector) return Eval is
      Ev : Eval :=
        Checked (V, [N_S1'Access, N_S2'Access, N_S3'Access], 4);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         S1 : constant Long_Float := V (V'First);
         S2 : constant Long_Float := V (V'First + 1);
         S3 : constant Long_Float := V (V'First + 2);
         R  : constant Long_Float :=
           Sqrt ((S1 - S2) * (S1 - S2) + (S2 - S3) * (S2 - S3)
                 + (S3 - S1) * (S3 - S1));
         Kk : constant Long_Float := 6.0 * R;
      begin
         Ev.Value := R / 3.0;
         Ev.Grad (1) := 2.0 * (2.0 * S1 - S2 - S3) / Kk;
         Ev.Grad (2) := 2.0 * (2.0 * S2 - S1 - S3) / Kk;
         Ev.Grad (3) := 2.0 * (2.0 * S3 - S1 - S2) / Kk;
         return Ev;
      end;
   end Octahedral_Shear_Stress;

   function Von_Mises_Stress (V : Vector) return Eval is
      Ev : Eval :=
        Checked (V, [N_XX'Access, N_YY'Access, N_ZZ'Access, N_XY'Access,
                     N_YZ'Access, N_ZX'Access], 7);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         X : constant Vector (1 .. 6) := V;
         Q : constant Long_Float :=
           0.5 * ((X (1) - X (2)) ** 2 + (X (2) - X (3)) ** 2
                  + (X (3) - X (1)) ** 2)
           + 3.0 * (X (4) * X (4) + X (5) * X (5) + X (6) * X (6));
         R : constant Long_Float := Sqrt (Q);
         Kk : constant Long_Float := 2.0 * R;
      begin
         Ev.Value := R;
         Ev.Grad (1) := (2.0 * X (1) - X (2) - X (3)) / Kk;
         Ev.Grad (2) := (2.0 * X (2) - X (1) - X (3)) / Kk;
         Ev.Grad (3) := (2.0 * X (3) - X (1) - X (2)) / Kk;
         Ev.Grad (4) := 6.0 * X (4) / Kk;
         Ev.Grad (5) := 6.0 * X (5) / Kk;
         Ev.Grad (6) := 6.0 * X (6) / Kk;
         return Ev;
      end;
   end Von_Mises_Stress;

   function Tresca_Stress (V : Vector) return Eval is
      Ev : Eval :=
        Checked (V, [N_S1'Access, N_S2'Access, N_S3'Access], 4);
      Hi, Lo : Positive := 1;
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         X : constant Vector (1 .. 3) := V;
      begin
         for I in 2 .. 3 loop
            if X (I) > X (Hi) then
               Hi := I;
            end if;
            if X (I) < X (Lo) then
               Lo := I;
            end if;
         end loop;
         if Hi /= Lo then
            Ev.Grad (Hi) := 1.0;
            Ev.Grad (Lo) := -1.0;
         end if;
         Ev.Value := X (Hi) - X (Lo);
         return Ev;
      end;
   end Tresca_Stress;

   --  Num / Den with the derivatives; Den not above 0 means no load.
   procedure Ratio
     (Ev : in out Eval; Num : Long_Float; D_Num : Vector;
      Den : Long_Float; D_Den : Vector) is
   begin
      if Den <= 0.0 then
         Ev.No_Load := True;
         return;
      end if;
      Ev.Value := Num / Den;
      for I in 1 .. Ev.Count loop
         Ev.Grad (I) := (D_Num (I) - Ev.Value * D_Den (I)) / Den;
      end loop;
   end Ratio;

   function Von_Mises_Safety_Factor (V : Vector) return Eval is
      Bad : constant Eval := Checked (V (V'Last .. V'Last), [N_Sy'Access], 1);
   begin
      if V'Length /= 7 then
         return Failed (Make_Error (Out_Of_Range, "values"));
      elsif Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         X  : constant Vector (1 .. 7) := V;
         Vm : constant Eval := Von_Mises_Stress (X (1 .. 6));
         Ev : Eval := (Count => 7, others => <>);
         D_Num : Vector (1 .. 7) := [others => 0.0];
         D_Den : Vector (1 .. 7) := [others => 0.0];
      begin
         if Vm.Status /= Ok then
            return Vm;
         end if;
         D_Num (7) := 1.0;
         D_Den (1 .. 6) := Vm.Grad (1 .. 6);
         Ratio (Ev, X (7), D_Num, Vm.Value, D_Den);
         return Ev;
      end;
   end Von_Mises_Safety_Factor;

   function Tresca_Safety_Factor (V : Vector) return Eval is
   begin
      if V'Length /= 4 then
         return Failed (Make_Error (Out_Of_Range, "values"));
      end if;
      declare
         X   : constant Vector (1 .. 4) := V;
         Bad : constant Eval := Checked (X (4 .. 4), [N_Sy'Access], 1);
         T   : constant Eval := Tresca_Stress (X (1 .. 3));
         Ev  : Eval := (Count => 4, others => <>);
      begin
         if Bad.Status /= Ok then
            return Bad;
         elsif T.Status /= Ok then
            return T;
         end if;
         Ratio (Ev, X (4), [0.0, 0.0, 0.0, 1.0], T.Value,
                [T.Grad (1), T.Grad (2), T.Grad (3), 0.0]);
         return Ev;
      end;
   end Tresca_Safety_Factor;

   --  The checks that the four static criteria share.
   function Pair_Checked (V : Vector) return Eval is
      Ev : constant Eval := Checked (V, [N_Pair_1'Access, N_Pair_3'Access,
                                         N_Sut'Access, N_Suc'Access], 3);
   begin
      if Ev.Status = Ok and then V (V'First) < V (V'First + 1) then
         return Failed (Make_Error (Out_Of_Range, "s1"));
      end if;
      return Ev;
   end Pair_Checked;

   function Tension (X : Vector; Ev : in out Eval) return Long_Float is
      G : Eval := (Count => 4, others => <>);
   begin
      Ratio (G, X (3), [0.0, 0.0, 1.0, 0.0], X (1), [1.0, 0.0, 0.0, 0.0]);
      Ev := G;
      return G.Value;
   end Tension;

   function Max_Normal_Stress_Safety_Factor (V : Vector) return Eval is
      Ev : Eval := Pair_Checked (V);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         X : constant Vector (1 .. 4) := V;
         T : Eval := (Count => 4, others => <>);
         C : Eval := (Count => 4, others => <>);
      begin
         Ratio (T, X (3), [0.0, 0.0, 1.0, 0.0], X (1), [1.0, 0.0, 0.0, 0.0]);
         Ratio (C, X (4), [0.0, 0.0, 0.0, 1.0], -X (2), [0.0, -1.0, 0.0, 0.0]);
         if X (2) >= 0.0 then
            Ev := T;
         elsif X (1) <= 0.0 then
            Ev := C;
         elsif not T.No_Load and then (C.No_Load or else T.Value <= C.Value) then
            Ev := T;
         else
            Ev := C;
         end if;
         if X (1) > 0.0 and then X (2) < 0.0 then
            Ev.Seams (1) :=
              (Active => True, G => T.Value - C.Value,
               Grad => [1 .. 4 => 0.0, others => 0.0],
               Name => Texts.To_Bounded_String
                 ("s1 and s3 (tension or compression governs)"));
            for I in 1 .. 4 loop
               Ev.Seams (1).Grad (I) := T.Grad (I) - C.Grad (I);
            end loop;
         end if;
         return Ev;
      end;
   end Max_Normal_Stress_Safety_Factor;

   function Coulomb_Mohr_Safety_Factor (V : Vector) return Eval is
      Ev : Eval := Pair_Checked (V);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         X : constant Vector (1 .. 4) := V;
      begin
         if X (2) >= 0.0 then
            Ratio (Ev, X (3), [0.0, 0.0, 1.0, 0.0], X (1), [1.0, 0.0, 0.0, 0.0]);
         elsif X (1) <= 0.0 then
            Ratio (Ev, X (4), [0.0, 0.0, 0.0, 1.0], -X (2), [0.0, -1.0, 0.0, 0.0]);
         else
            --  1/n = s1/Sut - s3/Suc
            declare
               D : constant Long_Float := X (1) / X (3) - X (2) / X (4);
               Dd : constant Vector (1 .. 4) :=
                 [1.0 / X (3), -1.0 / X (4), -X (1) / (X (3) * X (3)),
                  X (2) / (X (4) * X (4))];
            begin
               Ev.Value := 1.0 / D;
               for I in 1 .. 4 loop
                  Ev.Grad (I) := -Ev.Value * Ev.Value * Dd (I);
               end loop;
            end;
         end if;
         Ev.Seams (1) := (True, X (2), [2 => 1.0, others => 0.0],
                          Texts.To_Bounded_String ("s3 (sign change)"));
         Ev.Seams (2) := (True, X (1), [1 => 1.0, others => 0.0],
                          Texts.To_Bounded_String ("s1 (sign change)"));
         return Ev;
      end;
   end Coulomb_Mohr_Safety_Factor;

   function Modified_Mohr_Safety_Factor (V : Vector) return Eval is
      Ev : Eval := Pair_Checked (V);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         X : constant Vector (1 .. 4) := V;
      begin
         if X (4) < X (3) then
            return Failed (Make_Error (Out_Of_Range, "suc"));
         end if;
         if X (2) >= 0.0 or else (X (1) > 0.0 and then -X (2) <= X (1)) then
            Ratio (Ev, X (3), [0.0, 0.0, 1.0, 0.0], X (1), [1.0, 0.0, 0.0, 0.0]);
         elsif X (1) <= 0.0 then
            Ratio (Ev, X (4), [0.0, 0.0, 0.0, 1.0], -X (2), [0.0, -1.0, 0.0, 0.0]);
         else
            --  1/n = s1/Sut - (s1 + s3)/Suc
            declare
               D  : constant Long_Float := X (1) / X (3) - (X (1) + X (2)) / X (4);
               Dd : constant Vector (1 .. 4) :=
                 [1.0 / X (3) - 1.0 / X (4), -1.0 / X (4),
                  -X (1) / (X (3) * X (3)),
                  (X (1) + X (2)) / (X (4) * X (4))];
            begin
               Ev.Value := 1.0 / D;
               for I in 1 .. 4 loop
                  Ev.Grad (I) := -Ev.Value * Ev.Value * Dd (I);
               end loop;
            end;
         end if;
         Ev.Seams (1) := (True, X (1) + X (2), [1 | 2 => 1.0, others => 0.0],
                          Texts.To_Bounded_String ("s1 and s3 (|s3| = s1)"));
         Ev.Seams (2) := (True, X (2), [2 => 1.0, others => 0.0],
                          Texts.To_Bounded_String ("s3 (sign change)"));
         return Ev;
      end;
   end Modified_Mohr_Safety_Factor;

end Ricemath_Machdesign.Evals;
