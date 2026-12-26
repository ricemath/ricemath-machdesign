with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ricemath_Machdesign.Checks;

package body Ricemath_Machdesign.Evals is

   Pi : constant Long_Float := Long_Float (Ada.Numerics.Pi);

   function "**" (X, Y : Long_Float) return Long_Float
     renames Ada.Numerics.Long_Elementary_Functions."**";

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
         Z   : constant Checks.Values (1 .. V'Length) := Checks.Values (V);
         Chk : constant Result := Checks.Check (Z, N, From);
      begin
         if Chk.Status /= Ok then
            return Failed (Chk);
         end if;
      end;
      return (Count => V'Length, others => <>);
   end Checked;

   function Helical_Spring_Direct_Shear_Factor (V : Vector) return Eval is
      Bad : constant Eval := Checked (V, [N_C'Access], 1);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         C : constant Dual := Var (1, V (V'First));
      begin
         return To_Eval ((K (2.0) * C + K (1.0)) / (K (2.0) * C), 1);
      end;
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
   begin
      if V'Length /= 7 then
         return Failed (Make_Error (Out_Of_Range, "values"));
      end if;
      declare
         X  : constant Vector (1 .. 7) := V;
         Bad : constant Eval := Checked (X (7 .. 7), [N_Sy'Access], 1);
         Vm : constant Eval := Von_Mises_Stress (X (1 .. 6));
         Ev : Eval := (Count => 7, others => <>);
         D_Num : Vector (1 .. 7) := [others => 0.0];
         D_Den : Vector (1 .. 7) := [others => 0.0];
      begin
         if Bad.Status /= Ok then
            return Bad;
         elsif Vm.Status /= Ok then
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
               Grad => [others => 0.0],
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

   --  ------------------------------------------------------------ fatigue

   --  Finite values, then the values From .. To above 0 (names in Csv).
   function Chk
     (V : Vector; Csv : String; N : Positive;
      From : Positive := 1; To : Natural := Natural'Last) return Eval
   is
   begin
      if V'Length /= N then
         return Failed (Make_Error (Out_Of_Range, "values"));
      end if;
      declare
         Z   : constant Checks.Values (1 .. N) := Checks.Values (V);
         Res : constant Result := Checks.Check_List (Z, Csv, From, To);
      begin
         if Res.Status /= Ok then
            return Failed (Res);
         end if;
      end;
      return (Count => N, others => <>);
   end Chk;

   function Oor (Name : String) return Eval is
     (Failed (Make_Error (Out_Of_Range, Name)));

   type Line_Kind is (Goodman, Soderberg_Line, Gerber_Line, Elliptic_Line);

   --  1/n = D (A, B), A = sa/se, B = sm/strength (sm below 0 taken as 0).
   function Line_Eval (V : Vector; Line : Line_Kind) return Eval is
      Bad : Eval := Chk (V, "sa,sm,se,strength", 4, 3, 4);
   begin
      if Bad.Status /= Ok then
         return Bad;
      elsif V (V'First) < 0.0 then
         return Oor ("sa");
      end if;
      declare
         Sa : constant Long_Float := V (V'First);
         Sm : constant Long_Float := Long_Float'Max (V (V'First + 1), 0.0);
         Se : constant Long_Float := V (V'First + 2);
         St : constant Long_Float := V (V'First + 3);
         A  : constant Long_Float := Sa / Se;
         B  : constant Long_Float := Sm / St;
         D, Dda, Ddb, R : Long_Float;
      begin
         case Line is
            when Goodman | Soderberg_Line =>
               D := A + B; Dda := 1.0; Ddb := 1.0;
            when Gerber_Line =>
               R := Sqrt (A * A + 4.0 * B * B);
               if R = 0.0 then
                  D := 0.0; Dda := 0.0; Ddb := 0.0;
               else
                  D := (A + R) / 2.0; Dda := (1.0 + A / R) / 2.0;
                  Ddb := 2.0 * B / R;
               end if;
            when Elliptic_Line =>
               R := Sqrt (A * A + B * B);
               if R = 0.0 then
                  D := 0.0; Dda := 0.0; Ddb := 0.0;
               else
                  D := R; Dda := A / R; Ddb := B / R;
               end if;
         end case;
         if D <= 0.0 then
            Bad.No_Load := True;
            return Bad;
         end if;
         declare
            N  : constant Long_Float := 1.0 / D;
            N2 : constant Long_Float := N * N;
            Active : constant Long_Float := (if V (V'First + 1) > 0.0 then 1.0 else 0.0);
         begin
            Bad.Value := N;
            Bad.Grad (1 .. 4) :=
              [-N2 * Dda / Se, -N2 * Ddb / St * Active,
               N2 * Dda * Sa / (Se * Se), N2 * Ddb * Sm / (St * St)];
            Bad.Seams (1) := (True, V (V'First + 1), [2 => 1.0, others => 0.0],
                              Texts.To_Bounded_String ("sm"));
            return Bad;
         end;
      end;
   end Line_Eval;

   function Modified_Goodman (V : Vector) return Eval is (Line_Eval (V, Goodman));
   function Soderberg (V : Vector) return Eval is (Line_Eval (V, Soderberg_Line));
   function Gerber (V : Vector) return Eval is (Line_Eval (V, Gerber_Line));
   function Elliptic (V : Vector) return Eval is (Line_Eval (V, Elliptic_Line));

   function Langer_First_Cycle (V : Vector) return Eval is
      Ev : Eval := Chk (V, "sa,sm,sy", 3, 3, 3);
   begin
      if Ev.Status /= Ok then
         return Ev;
      elsif V (V'First) < 0.0 then
         return Oor ("sa");
      end if;
      declare
         Sm : constant Long_Float := V (V'First + 1);
         T  : constant Long_Float := V (V'First) + abs Sm;
         N  : Long_Float;
         Sign : constant Long_Float := (if Sm < 0.0 then -1.0 else 1.0);
      begin
         if T <= 0.0 then
            Ev.No_Load := True;
            return Ev;
         end if;
         N := V (V'First + 2) / T;
         Ev.Value := N;
         Ev.Grad (1 .. 3) := [-N / T, -N / T * Sign, 1.0 / T];
         Ev.Seams (1) := (True, Sm, [2 => 1.0, others => 0.0],
                          Texts.To_Bounded_String ("sm"));
         return Ev;
      end;
   end Langer_First_Cycle;

   function Surface_Factor (V : Vector) return Eval is
      Ev : Eval := Chk (V, "sut,a,b", 3, 1, 2);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         Sut : constant Long_Float := V (V'First) / 1.0e6;
         A   : constant Long_Float := V (V'First + 1);
         B   : constant Long_Float := V (V'First + 2);
         Raw : constant Long_Float := A * Sut ** B;
         G   : constant Vector (1 .. 3) :=
           [B * Raw / V (V'First), Raw / A,
            Raw * Ada.Numerics.Long_Elementary_Functions.Log (Sut)];
      begin
         if Raw >= 1.0 then
            Ev.Value := 1.0;
         else
            Ev.Value := Raw;
            Ev.Grad (1 .. 3) := G;
         end if;
         Ev.Seams (1) := (True, 1.0 - Raw, [-G (1), -G (2), -G (3), others => 0.0],
                          Texts.To_Bounded_String ("sut"));
         return Ev;
      end;
   end Surface_Factor;

   function Log_E (X : Long_Float) return Long_Float renames
     Ada.Numerics.Long_Elementary_Functions.Log;

   --  The common checks of the Basquin line: sut, se, f at positions 2 .. 4
   --  (sut above 0, se above 0, f from 0.5 to 1, f sut above se).
   function Basquin_Check (V : Vector; Csv : String) return Eval is
      Ev : constant Eval := Chk (V, Csv, 4, 1, 3);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         Sut : constant Long_Float := V (V'First + 1);
         Se  : constant Long_Float := V (V'First + 2);
         F   : constant Long_Float := V (V'First + 3);
      begin
         if Sut <= 0.0 then
            return Oor ("sut");
         elsif Se <= 0.0 then
            return Oor ("se");
         elsif F < 0.5 or else F > 1.0 then
            return Oor ("f");
         elsif F * Sut <= Se then
            return Oor ("se");
         end if;
      end;
      return Ev;
   end Basquin_Check;

   function Basquin_Strength (V : Vector) return Eval is
      Ev : Eval := Chk (V, "cycles,sut,se,f", 4);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      if V (V'First) <= 0.0 then
         return Oor ("cycles");
      end if;
      declare
         B : constant Eval := Basquin_Check (V, "cycles,sut,se,f");
      begin
         if B.Status /= Ok then
            return B;
         end if;
      end;
      if V (V'First) < 1.0e3 or else V (V'First) > 1.0e6 then
         return Oor ("cycles");
      end if;
      declare
         N   : constant Dual := Var (1, V (V'First));
         Sut : constant Dual := Var (2, V (V'First + 1));
         Se  : constant Dual := Var (3, V (V'First + 2));
         F   : constant Dual := Var (4, V (V'First + 3));
         A   : constant Dual := F * Sut * F * Sut / Se;
         Ba  : constant Dual :=
           K (-1.0 / (3.0 * Log_E (10.0))) * Ln (F * Sut / Se);
      begin
         Ev := To_Eval (A * Pow_D (N, Ba), 4);
      end;
      Ev.Seams (1) := (True, V (V'First) - 1.0e3, [1 => 1.0, others => 0.0],
                       Texts.To_Bounded_String ("cycles"));
      Ev.Seams (2) := (True, 1.0e6 - V (V'First), [1 => -1.0, others => 0.0],
                       Texts.To_Bounded_String ("cycles"));
      Ev.Seams (3) := (True, V (V'First + 3) - 0.5, [4 => 1.0, others => 0.0],
                       Texts.To_Bounded_String ("f"));
      Ev.Seams (4) := (True, 1.0 - V (V'First + 3), [4 => -1.0, others => 0.0],
                       Texts.To_Bounded_String ("f"));
      return Ev;
   end Basquin_Strength;

   function Basquin_Cycles (V : Vector) return Eval is
      Ev : Eval := Chk (V, "sa,sut,se,f", 4);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      if V (V'First) <= 0.0 then
         return Oor ("sa");
      end if;
      declare
         B : constant Eval := Basquin_Check (V, "sa,sut,se,f");
      begin
         if B.Status /= Ok then
            return B;
         end if;
      end;
      if V (V'First) < V (V'First + 2) then
         Ev.No_Failure := True;
         return Ev;
      elsif V (V'First) > V (V'First + 3) * V (V'First + 1) then
         return Oor ("sa");
      end if;
      declare
         Sa  : constant Dual := Var (1, V (V'First));
         Sut : constant Dual := Var (2, V (V'First + 1));
         Se  : constant Dual := Var (3, V (V'First + 2));
         F   : constant Dual := Var (4, V (V'First + 3));
         A   : constant Dual := F * Sut * F * Sut / Se;
         Ba  : constant Dual :=
           K (-1.0 / (3.0 * Log_E (10.0))) * Ln (F * Sut / Se);
      begin
         Ev := To_Eval (Exp (Ln (Sa / A) / Ba), 4);
      end;
      Ev.Seams (1) := (True, V (V'First + 3) - 0.5, [4 => 1.0, others => 0.0],
                       Texts.To_Bounded_String ("f"));
      Ev.Seams (2) := (True, 1.0 - V (V'First + 3), [4 => -1.0, others => 0.0],
                       Texts.To_Bounded_String ("f"));
      return Ev;
   end Basquin_Cycles;

   --  ----------------------------------------------------------- fracture

   function Fatigue_Notch_Factor (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "kt,q", 2, 3, 2);
   begin
      if Ev.Status /= Ok then
         return Ev;
      elsif V (V'First) < 1.0 then
         return Oor ("kt");
      elsif V (V'First + 1) < 0.0 or else V (V'First + 1) > 1.0 then
         return Oor ("q");
      end if;
      declare
         Kt : constant Dual := Var (1, V (V'First));
         Q  : constant Dual := Var (2, V (V'First + 1));
      begin
         return To_Eval (K (1.0) + Q * (Kt - K (1.0)), 2);
      end;
   end Fatigue_Notch_Factor;

   function Notch_Sensitivity_Peterson (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "r,a", 2, 1, 1);
   begin
      if Ev.Status /= Ok then
         return Ev;
      elsif V (V'First + 1) < 0.0 then
         return Oor ("a");
      end if;
      declare
         R : constant Dual := Var (1, V (V'First));
         A : constant Dual := Var (2, V (V'First + 1));
      begin
         return To_Eval (K (1.0) / (K (1.0) + A / R), 2);
      end;
   end Notch_Sensitivity_Peterson;

   function Notch_Sensitivity_Neuber (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "r,rho", 2, 1, 1);
   begin
      if Ev.Status /= Ok then
         return Ev;
      elsif V (V'First + 1) < 0.0 then
         return Oor ("rho");
      end if;
      declare
         R   : constant Dual := Var (1, V (V'First));
         Rho : constant Dual := Var (2, V (V'First + 1));
         --  Sqrt has no finite slope at 0: the slope for rho is 0 there.
         S   : constant Dual :=
           (if V (V'First + 1) = 0.0 then K (0.0) else Sqrt (Rho / R));
      begin
         return To_Eval (K (1.0) / (K (1.0) + S), 2);
      end;
   end Notch_Sensitivity_Neuber;

   function Mode_I_Stress_Intensity (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "sigma,a,y", 3);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         S : constant Dual := Var (1, V (V'First));
         A : constant Dual := Var (2, V (V'First + 1));
         Y : constant Dual := Var (3, V (V'First + 2));
      begin
         return To_Eval (Y * S * Sqrt (K (Pi) * A), 3);
      end;
   end Mode_I_Stress_Intensity;

   function Critical_Crack_Length (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "kic,sigma,y", 3);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         Kic : constant Dual := Var (1, V (V'First));
         S   : constant Dual := Var (2, V (V'First + 1));
         Y   : constant Dual := Var (3, V (V'First + 2));
         R   : constant Dual := Kic / (Y * S);
      begin
         return To_Eval (R * R / K (Pi), 3);
      end;
   end Critical_Crack_Length;

   function Paris_C_To_SI (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "c,m", 2, 1, 1);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         C : constant Dual := Var (1, V (V'First));
         M : constant Dual := Var (2, V (V'First + 1));
      begin
         --  C_SI = C 1e-3 (1e-6)^m: mm to m, and MPa to Pa for dK.
         return To_Eval (C * K (1.0 / 1000.0) * Pow_D (K (1.0 / 1.0e6), M), 2);
      end;
   end Paris_C_To_SI;

   function Paris_Cycles (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "a0,af,delta_sigma,y,c,m", 6, 1, 5);
   begin
      if Ev.Status /= Ok then
         return Ev;
      elsif V (V'First + 1) <= V (V'First) then
         return Oor ("af");
      end if;
      declare
         A0  : constant Dual := Var (1, V (V'First));
         Af  : constant Dual := Var (2, V (V'First + 1));
         Ds  : constant Dual := Var (3, V (V'First + 2));
         Y   : constant Dual := Var (4, V (V'First + 3));
         C   : constant Dual := Var (5, V (V'First + 4));
         M   : constant Dual := Var (6, V (V'First + 5));
         E   : constant Dual := K (1.0) - M * K (0.5);
         L   : constant Dual := Ln (Af / A0);
         G   : constant Dual := Expm1_Over_X (E * L);
         Num : constant Dual := Pow_D (A0, E) * L * G;
         Den : constant Dual :=
           C * Pow_D (Y * Ds, M) * Pow_D (K (Pi), M * K (0.5));
      begin
         return To_Eval (Num / Den, 6);
      end;
   end Paris_Cycles;

   function Criterion (V : Vector; Csv : String; Weight : Long_Float) return Eval is
      Ev : constant Eval := Chk (V, Csv, 4, 4, 4);
   begin
      if Ev.Status /= Ok then
         return Ev;
      elsif V (V'First) < 0.0 then
         return Oor (Csv (Csv'First .. Ada.Strings.Fixed.Index (Csv, ",") - 1));
      end if;
      declare
         X : constant Dual := Var (1, V (V'First));
         H : constant Dual := Var (2, V (V'First + 1));
         A : constant Dual := Var (3, V (V'First + 2));
         B : constant Dual := Var (4, V (V'First + 3));
         D : constant Dual := X + K (Weight) * A * H;
      begin
         if D.V <= 0.0 then
            return Oor ("loads");
         end if;
         return To_Eval (B / D, 4);
      end;
   end Criterion;

   function Sines_Criterion (V : Vector) return Eval is
     (Criterion (V, "tau_oct_a,sigma_h_mean,alpha,beta", 3.0));

   function Crossland_Criterion (V : Vector) return Eval is
     (Criterion (V, "sqrt_j2_a,sigma_h_max,alpha,beta", 1.0));

   function Sines_Beta (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "f", 1);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      return To_Eval (Sqrt (K (2.0)) * Var (1, V (V'First)) / K (3.0), 1);
   end Sines_Beta;

   function Crossland_Alpha (V : Vector) return Eval is
      Ev : constant Eval := Chk (V, "t,f", 2);
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         T : constant Dual := Var (1, V (V'First));
         F : constant Dual := Var (2, V (V'First + 1));
      begin
         return To_Eval ((T - F / Sqrt (K (3.0))) / (F / K (3.0)), 2);
      end;
   end Crossland_Alpha;

   --  ------------------------------------------------- drive and joint

   --  Finite values, then a rule for each value: '0' none, '1' not below 0,
   --  '2' above 0. Names are a comma list.
   function Rule_Eval (V : Vector; Names : String; Rules : String) return Eval is
      Start : Positive := Names'First;
      Pos   : Natural := 0;
      type Text_List is array (1 .. Rules'Length) of Positive;
      First, Last : Text_List := [others => 1];
   begin
      if V'Length /= Rules'Length then
         return Failed (Make_Error (Out_Of_Range, "values"));
      end if;
      for I in Names'Range loop
         if Names (I) = ',' or else I = Names'Last then
            Pos := Pos + 1;
            First (Pos) := Start;
            Last (Pos) := (if Names (I) = ',' then I - 1 else I);
            Start := I + 1;
         end if;
      end loop;
      for I in 1 .. V'Length loop
         if not Is_Finite (V (V'First + I - 1)) then
            return Failed (Make_Error
              (Not_Finite, Names (First (I) .. Last (I))));
         end if;
      end loop;
      for I in 1 .. V'Length loop
         declare
            X : constant Long_Float := V (V'First + I - 1);
            R : constant Character := Rules (Rules'First + I - 1);
         begin
            if (R = '1' and then X < 0.0) or else (R = '2' and then X <= 0.0) then
               return Failed (Make_Error
                 (Out_Of_Range, Names (First (I) .. Last (I))));
            end if;
         end;
      end loop;
      return (Count => V'Length, others => <>);
   end Rule_Eval;

   function Root2 (A, B, C, D : Dual) return Dual is
      R : constant Dual := K (4.0) * A * A + K (3.0) * B * B
                           + K (4.0) * C * C + K (3.0) * D * D;
   begin
      return (if R.V = 0.0 then K (0.0) else Sqrt (R));
   end Root2;

   function Root1 (A, B : Dual) return Dual is
      R : constant Dual := K (4.0) * A * A + K (3.0) * B * B;
   begin
      return (if R.V = 0.0 then K (0.0) else Sqrt (R));
   end Root1;

   --  Inputs in the order of the plain call; Safety puts d first.
   function Shaft (V : Vector; Elliptic_Line, Safety : Boolean) return Eval is
      Names : constant String :=
        (if Safety
         then (if Elliptic_Line then "d,ma,mm,ta,tm,se,sy,kf,kfs"
               else "d,ma,mm,ta,tm,se,sut,kf,kfs")
         else (if Elliptic_Line then "ma,mm,ta,tm,se,sy,kf,kfs,n"
               else "ma,mm,ta,tm,se,sut,kf,kfs,n"));
      Bad : constant Eval :=
        Rule_Eval (V, Names, (if Safety then "200002222" else "000022222"));
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         X : Vector (1 .. 9);
         Ma, Mm, Ta, Tm, Se, St, Kf, Kfs, N, D : Dual;
         S, Q : Dual;
      begin
         for I in 1 .. 9 loop
            X (I) := V (V'First + I - 1);
         end loop;
         if Safety then
            D := Var (1, X (1));
            Ma := Var (2, X (2)); Mm := Var (3, X (3));
            Ta := Var (4, X (4)); Tm := Var (5, X (5));
            Se := Var (6, X (6)); St := Var (7, X (7));
            Kf := Var (8, X (8)); Kfs := Var (9, X (9));
         else
            Ma := Var (1, X (1)); Mm := Var (2, X (2));
            Ta := Var (3, X (3)); Tm := Var (4, X (4));
            Se := Var (5, X (5)); St := Var (6, X (6));
            Kf := Var (7, X (7)); Kfs := Var (8, X (8));
            N := Var (9, X (9));
         end if;
         if Elliptic_Line then
            S := Root2 (Kf * Ma / Se, Kfs * Ta / Se, Kf * Mm / St, Kfs * Tm / St);
         else
            S := Root1 (Kf * Ma, Kfs * Ta) / Se + Root1 (Kf * Mm, Kfs * Tm) / St;
         end if;
         if Safety then
            if S.V <= 0.0 then
               return Failed (Make_Error (Out_Of_Range, "loads"));
            end if;
            Q := D * D * D * K (Pi) / K (16.0) / S;
         else
            Q := K (16.0) * N / K (Pi) * S;
            if Q.V <= 0.0 then
               return Failed (Make_Error (Out_Of_Range, "loads"));
            end if;
            Q := Pow (Q, 1.0 / 3.0);
         end if;
         return To_Eval (Q, 9);
      end;
   end Shaft;

   function Shaft_Diameter_De_Goodman (V : Vector) return Eval is
     (Shaft (V, False, False));
   function Shaft_Diameter_De_Elliptic (V : Vector) return Eval is
     (Shaft (V, True, False));
   function Shaft_Safety_Factor_De_Goodman (V : Vector) return Eval is
     (Shaft (V, False, True));
   function Shaft_Safety_Factor_De_Elliptic (V : Vector) return Eval is
     (Shaft (V, True, True));

   function Gear_Tooth_Bending_Stress (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "wt,b,m,y,k", "22222");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return To_Eval
        (Var (5, V (V'First + 4)) * Var (1, V (V'First))
         / (Var (2, V (V'First + 1)) * Var (3, V (V'First + 2))
            * Var (4, V (V'First + 3))), 5);
   end Gear_Tooth_Bending_Stress;

   function Gear_Tooth_Contact_Stress (V : Vector) return Eval is
      Bad : constant Eval :=
        Rule_Eval (V, "wt,b,d1,d2,pressure_angle,ze,k", "2220022");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         X : constant Vector (1 .. 7) := V;
         Angle_Ok : constant Boolean :=
           X (5) > 0.0 and then X (5) < Pi / 2.0;
      begin
         if X (4) = 0.0 or else not Angle_Ok
           or else 1.0 / X (3) + 1.0 / X (4) <= 0.0
         then
            return Failed (Make_Error
              (Out_Of_Range, (if Angle_Ok then "d2" else "pressure_angle")));
         end if;
         declare
            W    : constant Dual := Var (1, X (1));
            B    : constant Dual := Var (2, X (2));
            D1   : constant Dual := Var (3, X (3));
            D2   : constant Dual := Var (4, X (4));
            A    : constant Dual := Var (5, X (5));
            Ze   : constant Dual := Var (6, X (6));
            Kk   : constant Dual := Var (7, X (7));
            Curv : constant Dual := K (1.0) / D1 + K (1.0) / D2;
            R    : constant Dual :=
              K (2.0) * Kk * W * Curv / (B * Sin (A) * Cos (A));
         begin
            return To_Eval (Ze * Sqrt (R), 7);
         end;
      end;
   end Gear_Tooth_Contact_Stress;

   function Elastic_Coefficient (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "e1,nu1,e2,nu2", "2020");
   begin
      if Bad.Status /= Ok then
         return Bad;
      elsif V (V'First + 1) <= -1.0 or else V (V'First + 1) > 0.5 then
         return Failed (Make_Error (Out_Of_Range, "nu1"));
      elsif V (V'First + 3) <= -1.0 or else V (V'First + 3) > 0.5 then
         return Failed (Make_Error (Out_Of_Range, "nu2"));
      end if;
      declare
         E1  : constant Dual := Var (1, V (V'First));
         Nu1 : constant Dual := Var (2, V (V'First + 1));
         E2  : constant Dual := Var (3, V (V'First + 2));
         Nu2 : constant Dual := Var (4, V (V'First + 3));
         C   : constant Dual :=
           (K (1.0) - Nu1 * Nu1) / E1 + (K (1.0) - Nu2 * Nu2) / E2;
      begin
         return To_Eval (Sqrt (K (1.0) / (K (Pi) * C)), 4);
      end;
   end Elastic_Coefficient;

   function Bearing_Equivalent_Radial_Load (V : Vector) return Eval is
      Ev : Eval := Rule_Eval (V, "fr,fa,x,y,v", "11112");
   begin
      if Ev.Status /= Ok then
         return Ev;
      end if;
      declare
         Fr  : constant Long_Float := V (V'First);
         Fa  : constant Long_Float := V (V'First + 1);
         X   : constant Long_Float := V (V'First + 2);
         Y   : constant Long_Float := V (V'First + 3);
         Rot : constant Long_Float := V (V'First + 4);
         Formula : constant Long_Float := X * Rot * Fr + Y * Fa;
         Floor   : constant Long_Float := Rot * Fr;
      begin
         if Floor > Formula then
            Ev.Value := Floor;
            Ev.Grad (1 .. 5) := [Rot, 0.0, 0.0, 0.0, Fr];
         else
            Ev.Value := Formula;
            Ev.Grad (1 .. 5) := [X * Rot, Y, Rot * Fr, Fa, X * Fr];
         end if;
         if Fr > 0.0 then
            Ev.Seams (1) :=
              (True, Formula - Floor,
               [(X - 1.0) * Rot, Y, Rot * Fr, Fa, (X - 1.0) * Fr, others => 0.0],
               Texts.To_Bounded_String ("X V Fr + Y Fa equals V Fr (lower bound)"));
         end if;
         return Ev;
      end;
   end Bearing_Equivalent_Radial_Load;

   function Bearing_L10_Life (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "c10,p,exponent", "222");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return To_Eval
        (Pow_D (Var (1, V (V'First)) / Var (2, V (V'First + 1)),
                Var (3, V (V'First + 2))), 3);
   end Bearing_L10_Life;

   function Bearing_L10_Hours (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "c10,p,exponent,speed", "2222");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         L : constant Dual :=
           Pow_D (Var (1, V (V'First)) / Var (2, V (V'First + 1)),
                  Var (3, V (V'First + 2)));
      begin
         return To_Eval (L * K (2500.0 / 9.0) / Var (4, V (V'First + 3)), 4);
      end;
   end Bearing_L10_Hours;

   function Neutral_Radius_Rectangle (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "r_i,h", "22");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         Ri : constant Dual := Var (1, V (V'First));
         H  : constant Dual := Var (2, V (V'First + 1));
      begin
         return To_Eval (H / Ln ((Ri + H) / Ri), 2);
      end;
   end Neutral_Radius_Rectangle;

   function Neutral_Radius_Circle (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "r_c,radius", "22");
   begin
      if Bad.Status /= Ok then
         return Bad;
      elsif V (V'First + 1) >= V (V'First) then
         return Failed (Make_Error (Out_Of_Range, "radius"));
      end if;
      declare
         Rc : constant Dual := Var (1, V (V'First));
         R  : constant Dual := Var (2, V (V'First + 1));
      begin
         return To_Eval ((Rc + Sqrt (Rc * Rc - R * R)) / K (2.0), 2);
      end;
   end Neutral_Radius_Circle;

   function Neutral_Radius_Trapezoid (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "r_i,h,b_i,b_o", "2211");
   begin
      if Bad.Status /= Ok then
         return Bad;
      elsif V (V'First + 2) + V (V'First + 3) <= 0.0 then
         return Failed (Make_Error (Out_Of_Range, "b_i"));
      end if;
      declare
         Ri : constant Dual := Var (1, V (V'First));
         H  : constant Dual := Var (2, V (V'First + 1));
         Bi : constant Dual := Var (3, V (V'First + 2));
         Bo : constant Dual := Var (4, V (V'First + 3));
         S  : constant Dual := (Bo - Bi) / H;
         Area : constant Dual := H * (Bi + Bo) / K (2.0);
         Integral : constant Dual :=
           (Bi - S * Ri) * Ln ((Ri + H) / Ri) + S * H;
      begin
         return To_Eval (Area / Integral, 4);
      end;
   end Neutral_Radius_Trapezoid;

   function Neutral_Radius_T_Section (V : Vector) return Eval is
      Bad : constant Eval :=
        Rule_Eval (V, "r_i,flange_width,flange_thickness,web_thickness,web_height",
                   "22222");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         Ri : constant Dual := Var (1, V (V'First));
         Bf : constant Dual := Var (2, V (V'First + 1));
         Tf : constant Dual := Var (3, V (V'First + 2));
         Tw : constant Dual := Var (4, V (V'First + 3));
         Hw : constant Dual := Var (5, V (V'First + 4));
         R1 : constant Dual := Ri + Tf;
         Area : constant Dual := Bf * Tf + Tw * Hw;
         Integral : constant Dual :=
           Bf * Ln (R1 / Ri) + Tw * Ln ((R1 + Hw) / R1);
      begin
         return To_Eval (Area / Integral, 5);
      end;
   end Neutral_Radius_T_Section;

   function Curved_Beam_Eccentricity_Rectangle (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "r_i,h", "22");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         Ri : constant Dual := Var (1, V (V'First));
         H  : constant Dual := Var (2, V (V'First + 1));
         Rc : constant Dual := Ri + H / K (2.0);
         T  : constant Dual := H / (K (2.0) * Rc);
      begin
         if T.V < 0.3 then
            declare
               T2    : constant Dual := T * T;
               Power : Dual := T * T2;
               W     : Dual := K (0.0);
            begin
               for Term in 1 .. 24 loop
                  W := W + Power / K (Long_Float (2 * Term + 1));
                  Power := Power * T2;
               end loop;
               return To_Eval (Rc * W / (T + W), 2);
            end;
         else
            return To_Eval (Rc - H / Ln ((Ri + H) / Ri), 2);
         end if;
      end;
   end Curved_Beam_Eccentricity_Rectangle;

   function Curved_Beam_Eccentricity_Circle (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "r_c,radius", "22");
   begin
      if Bad.Status /= Ok then
         return Bad;
      elsif V (V'First + 1) >= V (V'First) then
         return Failed (Make_Error (Out_Of_Range, "radius"));
      end if;
      declare
         Rc : constant Dual := Var (1, V (V'First));
         R  : constant Dual := Var (2, V (V'First + 1));
         S  : constant Dual := Sqrt (Rc * Rc - R * R);
      begin
         return To_Eval (R * R / (K (2.0) * (Rc + S)), 2);
      end;
   end Curved_Beam_Eccentricity_Circle;

   function Interference_Fit_Pressure (V : Vector) return Eval is
      Bad : constant Eval :=
        Rule_Eval (V, "delta,r,r_i,r_o,e_i,nu_i,e_o,nu_o", "22122020");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         X : constant Vector (1 .. 8) := V;
      begin
         if X (3) >= X (2) then
            return Failed (Make_Error (Out_Of_Range, "r_i"));
         elsif X (4) <= X (2) then
            return Failed (Make_Error (Out_Of_Range, "r_o"));
         elsif X (6) <= -1.0 or else X (6) > 0.5 then
            return Failed (Make_Error (Out_Of_Range, "nu_i"));
         elsif X (8) <= -1.0 or else X (8) > 0.5 then
            return Failed (Make_Error (Out_Of_Range, "nu_o"));
         end if;
         declare
            Delta : constant Dual := Var (1, X (1));
            R   : constant Dual := Var (2, X (2));
            Ri  : constant Dual := Var (3, X (3));
            Ro  : constant Dual := Var (4, X (4));
            Ei  : constant Dual := Var (5, X (5));
            Nui : constant Dual := Var (6, X (6));
            Eo  : constant Dual := Var (7, X (7));
            Nuo : constant Dual := Var (8, X (8));
            R2  : constant Dual := R * R;
            Ri2 : constant Dual := Ri * Ri;
            Ro2 : constant Dual := Ro * Ro;
            Hub : constant Dual := ((Ro2 + R2) / (Ro2 - R2) + Nuo) / Eo;
            Shaft_C : constant Dual := ((R2 + Ri2) / (R2 - Ri2) - Nui) / Ei;
         begin
            return To_Eval (Delta / (R * (Hub + Shaft_C)), 8);
         end;
      end;
   end Interference_Fit_Pressure;

   function Screw_Bad (V : Vector) return Eval is
      Bad : constant Eval :=
        Rule_Eval (V, "force,d,lead,mu,alpha,collar_mu,collar_d", "2221111");
   begin
      if Bad.Status = Ok and then V (V'First + 4) >= Pi / 2.0 then
         return Failed (Make_Error (Out_Of_Range, "alpha"));
      end if;
      return Bad;
   end Screw_Bad;

   function Power_Screw_Raise_Torque (V : Vector) return Eval is
      Bad : constant Eval := Screw_Bad (V);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         F  : constant Dual := Var (1, V (V'First));
         D  : constant Dual := Var (2, V (V'First + 1));
         L  : constant Dual := Var (3, V (V'First + 2));
         Mu : constant Dual := Var (4, V (V'First + 3));
         Al : constant Dual := Var (5, V (V'First + 4));
         Mc : constant Dual := Var (6, V (V'First + 5));
         Dc : constant Dual := Var (7, V (V'First + 6));
         S  : constant Dual := K (1.0) / Cos (Al);
         Den : constant Dual := K (Pi) * D - Mu * L * S;
      begin
         if Den.V <= 0.0 then
            return Failed (Make_Error (Out_Of_Range, "mu"));
         end if;
         return To_Eval
           (F * D / K (2.0) * (L + K (Pi) * Mu * D * S) / Den
            + F * Mc * Dc / K (2.0), 7);
      end;
   end Power_Screw_Raise_Torque;

   function Power_Screw_Lower_Torque (V : Vector) return Eval is
      Bad : constant Eval := Screw_Bad (V);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         F  : constant Dual := Var (1, V (V'First));
         D  : constant Dual := Var (2, V (V'First + 1));
         L  : constant Dual := Var (3, V (V'First + 2));
         Mu : constant Dual := Var (4, V (V'First + 3));
         Al : constant Dual := Var (5, V (V'First + 4));
         Mc : constant Dual := Var (6, V (V'First + 5));
         Dc : constant Dual := Var (7, V (V'First + 6));
         S  : constant Dual := K (1.0) / Cos (Al);
         Den : constant Dual := K (Pi) * D + Mu * L * S;
      begin
         return To_Eval
           (F * D / K (2.0) * (K (Pi) * Mu * D * S - L) / Den
            + F * Mc * Dc / K (2.0), 7);
      end;
   end Power_Screw_Lower_Torque;

   function Power_Screw_Efficiency (V : Vector) return Eval is
      Bad : constant Eval := Rule_Eval (V, "force,lead,torque", "222");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return To_Eval
        (Var (1, V (V'First)) * Var (2, V (V'First + 1))
         / (K (2.0 * Pi) * Var (3, V (V'First + 2))), 3);
   end Power_Screw_Efficiency;

   function Clutch_Bad (V : Vector) return Eval is
      Bad : constant Eval :=
        Rule_Eval (V, "faces,mu,force,r_i,r_o", "21212");
   begin
      if Bad.Status = Ok and then V (V'First + 3) > V (V'First + 4) then
         return Failed (Make_Error (Out_Of_Range, "r_i"));
      end if;
      return Bad;
   end Clutch_Bad;

   function Clutch_Torque_Uniform_Wear (V : Vector) return Eval is
      Bad : constant Eval := Clutch_Bad (V);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      return To_Eval
        (Var (1, V (V'First)) * Var (2, V (V'First + 1))
         * Var (3, V (V'First + 2))
         * (Var (4, V (V'First + 3)) + Var (5, V (V'First + 4))) / K (2.0), 5);
   end Clutch_Torque_Uniform_Wear;

   function Clutch_Torque_Uniform_Pressure (V : Vector) return Eval is
      Bad : constant Eval := Clutch_Bad (V);
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      declare
         Ri : constant Dual := Var (4, V (V'First + 3));
         Ro : constant Dual := Var (5, V (V'First + 4));
         Shape : constant Dual := (Ro * Ro + Ro * Ri + Ri * Ri) / (Ro + Ri);
      begin
         return To_Eval
           (K (2.0) / K (3.0) * Var (1, V (V'First)) * Var (2, V (V'First + 1))
            * Var (3, V (V'First + 2)) * Shape, 5);
      end;
   end Clutch_Torque_Uniform_Pressure;

end Ricemath_Machdesign.Evals;
