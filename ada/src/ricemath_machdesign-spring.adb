with Ada.Numerics;

package body Ricemath_Machdesign.Spring is

   Pi : constant Long_Float := Long_Float (Ada.Numerics.Pi);

   type Values is array (Positive range <>) of Long_Float;
   type Name_List is array (Positive range <>) of access constant String;

   N_Force  : aliased constant String := "force";
   N_D_Mean : aliased constant String := "d_mean";
   N_D      : aliased constant String := "d";
   N_K      : aliased constant String := "k";
   N_C      : aliased constant String := "c";
   N_G      : aliased constant String := "g";
   N_Na     : aliased constant String := "na";

   function First_Not_Finite
     (V : Values; N : Name_List) return Natural is
   begin
      for I in V'Range loop
         if not Is_Finite (V (I)) then
            return I;
         end if;
      end loop;
      return 0;
   end First_Not_Finite;

   function First_Not_Positive
     (V : Values; N : Name_List; From : Positive) return Natural is
      pragma Unreferenced (N);
   begin
      for I in From .. V'Last loop
         if not (V (I) > 0.0) then
            return I;
         end if;
      end loop;
      return 0;
   end First_Not_Positive;

   --  Check finite, then positive from index From. Result Ok when all pass.
   function Check
     (V : Values; N : Name_List; From : Positive) return Result
   is
      Bad : Natural := First_Not_Finite (V, N);
   begin
      if Bad /= 0 then
         return Make_Error (Not_Finite, N (Bad).all);
      end if;
      Bad := First_Not_Positive (V, N, From);
      if Bad /= 0 then
         return Make_Error (Out_Of_Range, N (Bad).all);
      end if;
      return Make_Ok (0.0);
   end Check;

   function Finish (X : Long_Float; Arg : String) return Result is
   begin
      if Is_Finite (X) then
         return Make_Ok (X);
      end if;
      return Make_Error (Not_Finite, Arg);
   end Finish;

   function Helical_Spring_Direct_Shear_Factor (C : Long_Float) return Result is
      Chk : constant Result := Check ((1 => C), (1 => N_C'Access), 1);
   begin
      if Chk.Status /= Ok then
         return Chk;
      end if;
      return Finish ((2.0 * C + 1.0) / (2.0 * C), "c");
   end Helical_Spring_Direct_Shear_Factor;

   function Helical_Spring_Stress
     (Force, D_Mean, D : Long_Float) return Result
   is
      Chk : constant Result :=
        Check ((Force, D_Mean, D),
               (N_Force'Access, N_D_Mean'Access, N_D'Access), 2);
   begin
      if Chk.Status /= Ok then
         return Chk;
      end if;
      declare
         Cc : constant Long_Float := D_Mean / D;
         Ks : constant Long_Float := (2.0 * Cc + 1.0) / (2.0 * Cc);
      begin
         return Finish (Ks * 8.0 * Force * D_Mean / (Pi * D * D * D), "d");
      end;
   end Helical_Spring_Stress;

   function Helical_Spring_Stress_K
     (Force, D_Mean, D, K : Long_Float) return Result
   is
      Chk : constant Result :=
        Check ((Force, D_Mean, D, K),
               (N_Force'Access, N_D_Mean'Access, N_D'Access, N_K'Access), 2);
   begin
      if Chk.Status /= Ok then
         return Chk;
      end if;
      return Finish (K * 8.0 * Force * D_Mean / (Pi * D * D * D), "d");
   end Helical_Spring_Stress_K;

   function Helical_Spring_Rate
     (G, D, D_Mean, Na : Long_Float) return Result
   is
      Chk : constant Result :=
        Check ((G, D, D_Mean, Na),
               (N_G'Access, N_D'Access, N_D_Mean'Access, N_Na'Access), 1);
   begin
      if Chk.Status /= Ok then
         return Chk;
      end if;
      return Finish
        (D * D * D * D * G / (8.0 * D_Mean * D_Mean * D_Mean * Na), "d");
   end Helical_Spring_Rate;

end Ricemath_Machdesign.Spring;
