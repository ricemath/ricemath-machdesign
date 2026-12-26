with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Machdesign.Stress is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   --  The tolerance of the Jacobi stop: squared relative size.
   Tol_Jacobi : constant Long_Float := 1.0e-34;

   function Hypot (A, B : Long_Float) return Long_Float is
      X : constant Long_Float := abs A;
      Y : constant Long_Float := abs B;
      Big : constant Long_Float := Long_Float'Max (X, Y);
      Small : constant Long_Float := Long_Float'Min (X, Y);
   begin
      if Big = 0.0 then
         return 0.0;
      end if;
      return Big * Fn.Sqrt (1.0 + (Small / Big) ** 2);
   end Hypot;

   function Err (S : Status_Kind; Arg : String) return Result is
     (Make_Error (S, Arg));

   function Tensor_Failure (T : Tensor) return Result is
   begin
      if not Is_Finite (T.XX) then
         return Err (Not_Finite, "xx");
      elsif not Is_Finite (T.YY) then
         return Err (Not_Finite, "yy");
      elsif not Is_Finite (T.ZZ) then
         return Err (Not_Finite, "zz");
      elsif not Is_Finite (T.XY) then
         return Err (Not_Finite, "xy");
      elsif not Is_Finite (T.YZ) then
         return Err (Not_Finite, "yz");
      elsif not Is_Finite (T.ZX) then
         return Err (Not_Finite, "zx");
      end if;
      return Make_Ok (0.0);
   end Tensor_Failure;

   --  Failure of three principal stresses.
   function Triple_Failure (S1, S2, S3 : Long_Float) return Result is
   begin
      if not Is_Finite (S1) then
         return Err (Not_Finite, "sigma_1");
      elsif not Is_Finite (S2) then
         return Err (Not_Finite, "sigma_2");
      elsif not Is_Finite (S3) then
         return Err (Not_Finite, "sigma_3");
      end if;
      return Make_Ok (0.0);
   end Triple_Failure;

   function Positive_Failure (V : Long_Float; Arg : String) return Result is
   begin
      if not Is_Finite (V) then
         return Err (Not_Finite, Arg);
      elsif V <= 0.0 then
         return Err (Out_Of_Range, Arg);
      end if;
      return Make_Ok (0.0);
   end Positive_Failure;

   function To_Safety_Failure (F : Result) return Safety_Result is
     (Status => F.Status, Argument => F.Argument, Reason => F.Reason,
      others => <>);

   function Factor_Of (X : Long_Float; Infinite : Boolean) return Safety_Result
   is
   begin
      if Infinite then
         return (No_Load => True, others => <>);
      end if;
      return (Factor => X, others => <>);
   end Factor_Of;

   ---------------------------------------------------------------------

   function Stress_Transform_2d
     (Sigma_X, Sigma_Y, Tau_Xy, Theta : Long_Float) return Transform_Result
   is
      F : Result := Make_Ok (0.0);
   begin
      if not Is_Finite (Sigma_X) then
         F := Err (Not_Finite, "sigma_x");
      elsif not Is_Finite (Sigma_Y) then
         F := Err (Not_Finite, "sigma_y");
      elsif not Is_Finite (Tau_Xy) then
         F := Err (Not_Finite, "tau_xy");
      elsif not Is_Finite (Theta) then
         F := Err (Not_Finite, "theta");
      end if;
      if F.Status /= Ok then
         return (Status => F.Status, Argument => F.Argument,
                 Reason => F.Reason, others => <>);
      end if;
      declare
         S : constant Long_Float := Fn.Sin (2.0 * Theta);
         C : constant Long_Float := Fn.Cos (2.0 * Theta);
         D : constant Long_Float := (Sigma_X - Sigma_Y) / 2.0;
         X : constant Long_Float :=
           (Sigma_X + Sigma_Y) / 2.0 + D * C + Tau_Xy * S;
      begin
         return (Sigma_X => X, Sigma_Y => Sigma_X + Sigma_Y - X,
                 Tau => -D * S + Tau_Xy * C, others => <>);
      end;
   end Stress_Transform_2d;

   function Mohr_Circle_2d
     (Sigma_X, Sigma_Y, Tau_Xy : Long_Float) return Mohr_Result
   is
      F : Result := Make_Ok (0.0);
   begin
      if not Is_Finite (Sigma_X) then
         F := Err (Not_Finite, "sigma_x");
      elsif not Is_Finite (Sigma_Y) then
         F := Err (Not_Finite, "sigma_y");
      elsif not Is_Finite (Tau_Xy) then
         F := Err (Not_Finite, "tau_xy");
      end if;
      if F.Status /= Ok then
         return (Status => F.Status, Argument => F.Argument,
                 Reason => F.Reason, others => <>);
      end if;
      declare
         Centre : constant Long_Float := (Sigma_X + Sigma_Y) / 2.0;
         Radius : constant Long_Float := Hypot ((Sigma_X - Sigma_Y) / 2.0, Tau_Xy);
         Theta  : constant Long_Float :=
           (if Radius = 0.0 then 0.0
            else Fn.Arctan (2.0 * Tau_Xy, Sigma_X - Sigma_Y) / 2.0);
      begin
         return (Centre => Centre, Radius => Radius,
                 Sigma_1 => Centre + Radius, Sigma_2 => Centre - Radius,
                 Tau_Max => Radius, Theta_P => Theta, others => <>);
      end;
   end Mohr_Circle_2d;

   function Stress_Invariants_3d (T : Tensor) return Invariants_Result is
      F : constant Result := Tensor_Failure (T);
   begin
      if F.Status /= Ok then
         return (Status => F.Status, Argument => F.Argument,
                 Reason => F.Reason, others => <>);
      end if;
      return
        (I1 => T.XX + T.YY + T.ZZ,
         I2 => T.XX * T.YY + T.YY * T.ZZ + T.ZZ * T.XX
               - T.XY * T.XY - T.YZ * T.YZ - T.ZX * T.ZX,
         I3 => T.XX * T.YY * T.ZZ + 2.0 * T.XY * T.YZ * T.ZX
               - T.XX * T.YZ * T.YZ - T.YY * T.ZX * T.ZX
               - T.ZZ * T.XY * T.XY,
         others => <>);
   end Stress_Invariants_3d;

   function Principal_Stresses_3d (T : Tensor) return Principal_Result is
      F : constant Result := Tensor_Failure (T);
      type Matrix is array (1 .. 3, 1 .. 3) of Long_Float;
      A : Matrix :=
        [[T.XX, T.XY, T.ZX], [T.XY, T.YY, T.YZ], [T.ZX, T.YZ, T.ZZ]];
      type Pair is array (1 .. 3, 1 .. 2) of Positive;
      Pairs : constant Pair := [[1, 2], [2, 3], [1, 3]];
      W : array (1 .. 3) of Long_Float;
   begin
      if F.Status /= Ok then
         return (Status => F.Status, Argument => F.Argument,
                 Reason => F.Reason, others => <>);
      end if;
      for Sweep in 1 .. 60 loop
         declare
            Off  : constant Long_Float :=
              A (1, 2) ** 2 + A (2, 3) ** 2 + A (1, 3) ** 2;
            Diag : constant Long_Float :=
              A (1, 1) ** 2 + A (2, 2) ** 2 + A (3, 3) ** 2;
         begin
            exit when Off <= Tol_Jacobi * Diag or else Off = 0.0;
         end;
         for K in Pairs'Range (1) loop
            declare
               P : constant Positive := Pairs (K, 1);
               Q : constant Positive := Pairs (K, 2);
            begin
               if A (P, Q) /= 0.0 then
                  declare
                     Theta : constant Long_Float :=
                       (A (Q, Q) - A (P, P)) / (2.0 * A (P, Q));
                     Sign  : constant Long_Float :=
                       (if Theta < 0.0 then -1.0 else 1.0);
                     Tt    : constant Long_Float :=
                       (if Theta = 0.0 then 1.0
                        else Sign / (abs Theta + Fn.Sqrt (Theta * Theta + 1.0)));
                     C     : constant Long_Float := 1.0 / Fn.Sqrt (Tt * Tt + 1.0);
                     S     : constant Long_Float := Tt * C;
                  begin
                     for I in 1 .. 3 loop
                        declare
                           Akp : constant Long_Float := A (I, P);
                           Akq : constant Long_Float := A (I, Q);
                        begin
                           A (I, P) := C * Akp - S * Akq;
                           A (I, Q) := S * Akp + C * Akq;
                        end;
                     end loop;
                     for I in 1 .. 3 loop
                        declare
                           Apk : constant Long_Float := A (P, I);
                           Aqk : constant Long_Float := A (Q, I);
                        begin
                           A (P, I) := C * Apk - S * Aqk;
                           A (Q, I) := S * Apk + C * Aqk;
                        end;
                     end loop;
                  end;
               end if;
            end;
         end loop;
         pragma Unreferenced (Sweep);
      end loop;
      W := [A (1, 1), A (2, 2), A (3, 3)];
      --  Sort from large to small.
      for I in 1 .. 2 loop
         for J in 1 .. 3 - I loop
            if W (J) < W (J + 1) then
               declare
                  Tmp : constant Long_Float := W (J);
               begin
                  W (J) := W (J + 1);
                  W (J + 1) := Tmp;
               end;
            end if;
         end loop;
      end loop;
      return (S1 => W (1), S2 => W (2), S3 => W (3), others => <>);
   end Principal_Stresses_3d;

   function Octahedral_Shear_Stress (S1, S2, S3 : Long_Float) return Result is
      F : constant Result := Triple_Failure (S1, S2, S3);
   begin
      if F.Status /= Ok then
         return F;
      end if;
      return Make_Ok
        (Fn.Sqrt ((S1 - S2) * (S1 - S2) + (S2 - S3) * (S2 - S3)
                  + (S3 - S1) * (S3 - S1)) / 3.0);
   end Octahedral_Shear_Stress;

   function Von_Mises_Value (T : Tensor) return Long_Float is
     (Fn.Sqrt
        (0.5 * ((T.XX - T.YY) * (T.XX - T.YY) + (T.YY - T.ZZ) * (T.YY - T.ZZ)
                + (T.ZZ - T.XX) * (T.ZZ - T.XX))
         + 3.0 * (T.XY * T.XY + T.YZ * T.YZ + T.ZX * T.ZX)));

   function Von_Mises_Stress (T : Tensor) return Result is
      F : constant Result := Tensor_Failure (T);
   begin
      if F.Status /= Ok then
         return F;
      end if;
      return Make_Ok (Von_Mises_Value (T));
   end Von_Mises_Stress;

   function Tresca_Value (S1, S2, S3 : Long_Float) return Long_Float is
     (Long_Float'Max (S1, Long_Float'Max (S2, S3))
      - Long_Float'Min (S1, Long_Float'Min (S2, S3)));

   function Tresca_Stress (S1, S2, S3 : Long_Float) return Result is
      F : constant Result := Triple_Failure (S1, S2, S3);
   begin
      if F.Status /= Ok then
         return F;
      end if;
      return Make_Ok (Tresca_Value (S1, S2, S3));
   end Tresca_Stress;

   function Von_Mises_Safety_Factor (T : Tensor; Sy : Long_Float)
     return Safety_Result
   is
      F : Result := Positive_Failure (Sy, "sy");
   begin
      if F.Status = Ok then
         F := Tensor_Failure (T);
      end if;
      if F.Status /= Ok then
         return To_Safety_Failure (F);
      end if;
      declare
         Vm : constant Long_Float := Von_Mises_Value (T);
      begin
         return Factor_Of ((if Vm > 0.0 then Sy / Vm else 0.0), Vm <= 0.0);
      end;
   end Von_Mises_Safety_Factor;

   function Tresca_Safety_Factor (S1, S2, S3, Sy : Long_Float)
     return Safety_Result
   is
      F : Result := Positive_Failure (Sy, "sy");
   begin
      if F.Status = Ok then
         F := Triple_Failure (S1, S2, S3);
      end if;
      if F.Status /= Ok then
         return To_Safety_Failure (F);
      end if;
      declare
         Tr : constant Long_Float := Tresca_Value (S1, S2, S3);
      begin
         return Factor_Of ((if Tr > 0.0 then Sy / Tr else 0.0), Tr <= 0.0);
      end;
   end Tresca_Safety_Factor;

   --  Checks of s1 >= s3 and the strengths, in the order of the Rust code.
   function Pair_Failure (S1, S3, Sut, Suc : Long_Float) return Result is
      F : Result := Make_Ok (0.0);
   begin
      if not Is_Finite (S1) then
         return Err (Not_Finite, "s1");
      elsif not Is_Finite (S3) then
         return Err (Not_Finite, "s3");
      end if;
      F := Positive_Failure (Sut, "sut");
      if F.Status /= Ok then
         return F;
      end if;
      F := Positive_Failure (Suc, "suc");
      if F.Status /= Ok then
         return F;
      end if;
      if S1 < S3 then
         return Err (Out_Of_Range, "s1");
      end if;
      return Make_Ok (0.0);
   end Pair_Failure;

   --  Num / Den, or No_Load when Den <= 0.
   function Ratio (Num, Den : Long_Float) return Safety_Result is
     (Factor_Of ((if Den > 0.0 then Num / Den else 0.0), Den <= 0.0));

   function Max_Normal_Stress_Safety_Factor (S1, S3, Sut, Suc : Long_Float)
     return Safety_Result
   is
      F : constant Result := Pair_Failure (S1, S3, Sut, Suc);
   begin
      if F.Status /= Ok then
         return To_Safety_Failure (F);
      end if;
      declare
         Tn : constant Safety_Result := Ratio (Sut, S1);
         Cn : constant Safety_Result := Ratio (Suc, -S3);
      begin
         if S3 >= 0.0 then
            return Tn;
         elsif S1 <= 0.0 then
            return Cn;
         elsif Tn.Factor <= Cn.Factor then
            return Tn;
         else
            return Cn;
         end if;
      end;
   end Max_Normal_Stress_Safety_Factor;

   function Coulomb_Mohr_Safety_Factor (S1, S3, Sut, Suc : Long_Float)
     return Safety_Result
   is
      F : constant Result := Pair_Failure (S1, S3, Sut, Suc);
   begin
      if F.Status /= Ok then
         return To_Safety_Failure (F);
      end if;
      if S3 >= 0.0 then
         return Ratio (Sut, S1);
      elsif S1 <= 0.0 then
         return Ratio (Suc, -S3);
      end if;
      return Factor_Of (1.0 / (S1 / Sut - S3 / Suc), False);
   end Coulomb_Mohr_Safety_Factor;

   function Modified_Mohr_Safety_Factor (S1, S3, Sut, Suc : Long_Float)
     return Safety_Result
   is
      F : constant Result := Pair_Failure (S1, S3, Sut, Suc);
   begin
      if F.Status /= Ok then
         return To_Safety_Failure (F);
      end if;
      if Suc < Sut then
         return To_Safety_Failure (Err (Out_Of_Range, "suc"));
      end if;
      if S3 >= 0.0 or else (S1 > 0.0 and then -S3 <= S1) then
         return Ratio (Sut, S1);
      elsif S1 <= 0.0 then
         return Ratio (Suc, -S3);
      end if;
      return Factor_Of (1.0 / (S1 / Sut - (S1 + S3) / Suc), False);
   end Modified_Mohr_Safety_Factor;

end Ricemath_Machdesign.Stress;
