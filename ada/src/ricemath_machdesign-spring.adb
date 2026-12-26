with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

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
   N_Nt     : aliased constant String := "nt";
   N_Rho    : aliased constant String := "rho";

   function First_Not_Finite (V : Values) return Natural is
   begin
      for I in V'Range loop
         if not Is_Finite (V (I)) then
            return I;
         end if;
      end loop;
      return 0;
   end First_Not_Finite;

   function First_Not_Positive
     (V : Values; From : Positive) return Natural is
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
      Bad : Natural := First_Not_Finite (V);
   begin
      if Bad /= 0 then
         return Make_Error (Not_Finite, N (Bad).all);
      end if;
      Bad := First_Not_Positive (V, From);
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
      Chk : constant Result := Check ([C], [N_C'Access], 1);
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
        Check ([Force, D_Mean, D],
               [N_Force'Access, N_D_Mean'Access, N_D'Access], 2);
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
        Check ([Force, D_Mean, D, K],
               [N_Force'Access, N_D_Mean'Access, N_D'Access, N_K'Access], 2);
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
        Check ([G, D, D_Mean, Na],
               [N_G'Access, N_D'Access, N_D_Mean'Access, N_Na'Access], 1);
   begin
      if Chk.Status /= Ok then
         return Chk;
      end if;
      return Finish
        (D * D * D * D * G / (8.0 * D_Mean * D_Mean * D_Mean * Na), "d");
   end Helical_Spring_Rate;

   function Helical_Spring_Active_Coils
     (End_Kind : End_Type; Nt : Long_Float) return Result
   is
      Drop : constant Long_Float :=
        (case End_Kind is
            when Plain => 0.0,
            when Plain_Ground => 1.0,
            when Squared | Squared_Ground => 2.0);
   begin
      if not Is_Finite (Nt) then
         return Make_Error (Not_Finite, "nt");
      end if;
      if Nt - Drop <= 0.0 then
         return Make_Error (Out_Of_Range, "nt");
      end if;
      return Finish (Nt - Drop, "nt");
   end Helical_Spring_Active_Coils;

   function Helical_Spring_Solid_Length
     (End_Kind : End_Type; D, Nt : Long_Float) return Result
   is
      Chk : constant Result :=
        Check ([D, Nt], [N_D'Access, N_Nt'Access], 1);
      Add : constant Long_Float :=
        (case End_Kind is
            when Plain | Squared => 1.0,
            when Plain_Ground | Squared_Ground => 0.0);
   begin
      if Chk.Status = Not_Finite
        or else (Chk.Status = Out_Of_Range
                 and then Names.To_String (Chk.Argument) = "d")
      then
         return Chk;
      end if;
      if Nt + Add <= 0.0 then
         return Make_Error (Out_Of_Range, "nt");
      end if;
      return Finish (D * (Nt + Add), "d");
   end Helical_Spring_Solid_Length;

   function Helical_Spring_Surge_Frequency
     (Hold : End_Hold; G, D, D_Mean, Na, Rho : Long_Float) return Result
   is
      Chk : constant Result :=
        Check ([G, D, D_Mean, Na, Rho],
               [N_G'Access, N_D'Access, N_D_Mean'Access, N_Na'Access,
                N_Rho'Access], 1);
   begin
      if Chk.Status /= Ok then
         return Chk;
      end if;
      declare
         K   : constant Long_Float :=
           D * D * D * D * G / (8.0 * D_Mean * D_Mean * D_Mean * Na);
         M   : constant Long_Float :=
           Pi * Pi * D * D * D_Mean * Na * Rho / 4.0;
         Div : constant Long_Float :=
           (case Hold is when Both_Held => 2.0, when One_Free => 4.0);
      begin
         return Finish
           (Ada.Numerics.Long_Elementary_Functions.Sqrt (K / M) / Div, "d");
      end;
   end Helical_Spring_Surge_Frequency;

end Ricemath_Machdesign.Spring;
