with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Machdesign.Defaults;

package body Ricemath_Machdesign.Fatigue is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   Ln_10      : constant Long_Float := 2.302585092994046;
   Mpa        : constant Long_Float := 1.0e6;
   Mm_Per_M   : constant Long_Float := 1000.0;
   Cycles_Low : constant Long_Float := 1.0e3;
   Cycles_High : constant Long_Float := 1.0e6;
   F_Low      : constant Long_Float := 0.5;
   Marin_Max  : constant Long_Float := 1.5;

   --  Ok when X is finite and above 0.
   function Pos (X : Long_Float; Name : String) return Result is
   begin
      if not Is_Finite (X) then
         return Make_Error (Not_Finite, Name);
      elsif not (X > 0.0) then
         return Make_Error (Out_Of_Range, Name);
      end if;
      return Make_Ok (0.0);
   end Pos;

   --  The first value that is not finite gives Not_Finite.
   function Finite
     (V : Checks.Values; N : Checks.Name_List) return Result is
   begin
      for I in V'Range loop
         if not Is_Finite (V (I)) then
            return Make_Error (Not_Finite, N (I).all);
         end if;
      end loop;
      return Make_Ok (0.0);
   end Finite;

   N_Sut      : aliased constant String := "sut";
   N_Se       : aliased constant String := "se";
   N_F        : aliased constant String := "f";
   N_A        : aliased constant String := "a";
   N_B        : aliased constant String := "b";
   N_Sa       : aliased constant String := "sa";
   N_Sm       : aliased constant String := "sm";
   N_Sy       : aliased constant String := "sy";
   N_Cycles   : aliased constant String := "cycles";
   N_Strength : aliased constant String := "strength";
   N_Surface  : aliased constant String := "surface";
   N_Size     : aliased constant String := "size";
   N_Load     : aliased constant String := "load";
   N_Temp     : aliased constant String := "temperature";
   N_Reliab   : aliased constant String := "reliability";
   N_Misc     : aliased constant String := "miscellaneous";

   function Endurance_Eval
     (Ratio, Limit, Cap, Sut : Long_Float) return Result
   is
      Bad : constant Result := Pos (Sut, "sut");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      if Sut <= Limit then
         return Make_Ok (Ratio * Sut);
      end if;
      return Make_Ok (Cap);
   end Endurance_Eval;

   function Endurance_Limit_Estimate (Sut : Long_Float) return Result is
     (Endurance_Eval
        (Defaults.Nasa_Rp1123_Endurance_Ratio,
         Defaults.Nasa_Rp1123_Endurance_Sut_Limit,
         Defaults.Nasa_Rp1123_Endurance_Cap, Sut));

   function Endurance_Limit_Estimate_With
     (S : Settings.Settings_Record; Sut : Long_Float) return Result is
   begin
      if not Settings.Is_Valid (S) then
         return Make_Error (Bad_Setting, "endurance_limit");
      end if;
      return Endurance_Eval
        (Settings.Value (S, "endurance_limit.ratio"),
         Settings.Value (S, "endurance_limit.sut_limit"),
         Settings.Value (S, "endurance_limit.cap"), Sut);
   end Endurance_Limit_Estimate_With;

   function Size_Factor (Diameter : Long_Float) return Result is
      Bad : constant Result := Pos (Diameter, "diameter");
   begin
      if Bad.Status /= Ok then
         return Bad;
      end if;
      if Diameter > Defaults.Nasa_Rp1123_Valid_Max_Diameter then
         return Make_Error (Out_Of_Range, "diameter");
      end if;
      if Diameter <= Defaults.Nasa_Rp1123_Boundary then
         return Make_Ok
           (Fn."**" (Diameter / Defaults.Nasa_Rp1123_Reference_Diameter,
                     Defaults.Nasa_Rp1123_Exponent));
      end if;
      return Checks.Finish
        (Defaults.Nasa_Rp1123_Large_Coefficient
         * Fn."**" (Mm_Per_M * Diameter, Defaults.Nasa_Rp1123_Large_Exponent),
         "diameter");
   end Size_Factor;

   function Surface_Factor (Sut, A, B : Long_Float) return Result is
      Fin : constant Result :=
        Finite ([Sut, A, B], [N_Sut'Access, N_A'Access, N_B'Access]);
      Bad_Sut : constant Result := Pos (Sut, "sut");
      Bad_A   : constant Result := Pos (A, "a");
   begin
      if Fin.Status /= Ok then
         return Fin;
      elsif Bad_Sut.Status /= Ok then
         return Bad_Sut;
      elsif Bad_A.Status /= Ok then
         return Bad_A;
      end if;
      declare
         Raw : constant Long_Float := A * Fn."**" (Sut / Mpa, B);
      begin
         if not Is_Finite (Raw) then
            return Make_Error (Not_Finite, "sut");
         end if;
         return Make_Ok (Long_Float'Min (Raw, 1.0));
      end;
   end Surface_Factor;

   function Marin_Endurance_Limit
     (Se_Prime : Long_Float; Factors : Marin_Factors) return Marin_Result
   is
      List : constant array (1 .. 6) of Factor :=
        [Factors.Surface, Factors.Size, Factors.Load, Factors.Temperature,
         Factors.Reliability, Factors.Miscellaneous];
      Name : constant Checks.Name_List (1 .. 6) :=
        [N_Surface'Access, N_Size'Access, N_Load'Access, N_Temp'Access,
         N_Reliab'Access, N_Misc'Access];
      Out_R : Marin_Result;
      Value : Long_Float := Se_Prime;

      function Fail (S : Status_Kind; Arg : String) return Marin_Result is
         R : constant Result := Make_Error (S, Arg);
      begin
         return (Status => R.Status, Argument => R.Argument,
                 Reason => R.Reason, others => <>);
      end Fail;
   begin
      if not Is_Finite (Se_Prime) then
         return Fail (Not_Finite, "se_prime");
      end if;
      for I in List'Range loop
         if not Is_Finite (List (I).Value) then
            return Fail (Not_Finite, Name (I).all);
         end if;
      end loop;
      if not (Se_Prime > 0.0) then
         return Fail (Out_Of_Range, "se_prime");
      end if;
      for I in List'Range loop
         if List (I).Used then
            if not (List (I).Value > 0.0 and then List (I).Value <= Marin_Max)
            then
               return Fail (Out_Of_Range, Name (I).all);
            end if;
            Value := Value * List (I).Value;
            Out_R.Used (I) := True;
         end if;
      end loop;
      if not Is_Finite (Value) then
         return Fail (Not_Finite, "se_prime");
      end if;
      Out_R.Value := Value;
      return Out_R;
   end Marin_Endurance_Limit;

   --  Checks of the Basquin line on Sut, Se and F.
   function Basquin_Check (Sut, Se, F : Long_Float) return Result is
      R : Result := Pos (Sut, "sut");
   begin
      if R.Status /= Ok then
         return R;
      end if;
      R := Pos (Se, "se");
      if R.Status /= Ok then
         return R;
      end if;
      if not Is_Finite (F) then
         return Make_Error (Not_Finite, "f");
      elsif not (F in F_Low .. 1.0) then
         return Make_Error (Out_Of_Range, "f");
      elsif F * Sut <= Se then
         return Make_Error (Out_Of_Range, "se");
      end if;
      return Make_Ok (0.0);
   end Basquin_Check;

   function Line_A (Sut, Se, F : Long_Float) return Long_Float is
     (F * Sut * F * Sut / Se);

   function Line_B (Sut, Se, F : Long_Float) return Long_Float is
     (-(Fn.Log (F * Sut / Se) / Ln_10) / 3.0);

   function Basquin_Strength (Cycles, Sut, Se, F : Long_Float) return Result is
      Fin : constant Result :=
        Finite ([Cycles, Sut, Se, F],
                [N_Cycles'Access, N_Sut'Access, N_Se'Access, N_F'Access]);
      Bad : Result := Pos (Cycles, "cycles");
   begin
      if Fin.Status /= Ok then
         return Fin;
      elsif Bad.Status /= Ok then
         return Bad;
      end if;
      Bad := Basquin_Check (Sut, Se, F);
      if Bad.Status /= Ok then
         return Bad;
      elsif Cycles < Cycles_Low or else Cycles > Cycles_High then
         return Make_Error (Out_Of_Range, "cycles");
      end if;
      return Checks.Finish
        (Line_A (Sut, Se, F) * Fn."**" (Cycles, Line_B (Sut, Se, F)),
         "cycles");
   end Basquin_Strength;

   function Basquin_Cycles
     (Sa_Reversed, Sut, Se, F : Long_Float) return Life_Result
   is
      Fin : constant Result :=
        Finite ([Sa_Reversed, Sut, Se, F],
                [N_Sa'Access, N_Sut'Access, N_Se'Access, N_F'Access]);
      Bad : Result := Pos (Sa_Reversed, "sa");

      function Fail (R : Result) return Life_Result is
        (Status => R.Status, Argument => R.Argument, Reason => R.Reason,
         others => <>);
   begin
      if Fin.Status /= Ok then
         return Fail (Fin);
      elsif Bad.Status /= Ok then
         return Fail (Bad);
      end if;
      Bad := Basquin_Check (Sut, Se, F);
      if Bad.Status /= Ok then
         return Fail (Bad);
      elsif Sa_Reversed < Se then
         return (No_Failure => True, others => <>);
      elsif Sa_Reversed > F * Sut then
         return Fail (Make_Error (Out_Of_Range, "sa"));
      end if;
      declare
         A : constant Long_Float := Line_A (Sut, Se, F);
         B : constant Long_Float := Line_B (Sut, Se, F);
         N : constant Long_Float := Fn.Exp (Fn.Log (Sa_Reversed / A) / B);
      begin
         if not Is_Finite (N) then
            return Fail (Make_Error (Not_Finite, "sa"));
         end if;
         return (Value => N, others => <>);
      end;
   end Basquin_Cycles;

   type Line_Kind is (Goodman, Soderberg_Line, Gerber_Line, Elliptic_Line);

   function Safety_Fail (R : Result) return Safety_Result is
     (Status => R.Status, Argument => R.Argument, Reason => R.Reason,
      others => <>);

   function Safety_Of (D : Long_Float) return Safety_Result is
   begin
      if D <= 0.0 then
         return (No_Load => True, others => <>);
      end if;
      return (Value => 1.0 / D, others => <>);
   end Safety_Of;

   function Line
     (Kind : Line_Kind; Sa, Sm, Se, Strength : Long_Float) return Safety_Result
   is
      Fin : constant Result :=
        Finite ([Sa, Sm, Se, Strength],
                [N_Sa'Access, N_Sm'Access, N_Se'Access, N_Strength'Access]);
      Bad : Result;
   begin
      if Fin.Status /= Ok then
         return Safety_Fail (Fin);
      elsif Sa < 0.0 then
         return Safety_Fail (Make_Error (Out_Of_Range, "sa"));
      end if;
      Bad := Pos (Se, "se");
      if Bad.Status /= Ok then
         return Safety_Fail (Bad);
      end if;
      Bad := Pos (Strength, "strength");
      if Bad.Status /= Ok then
         return Safety_Fail (Bad);
      end if;
      declare
         Mean : constant Long_Float := Long_Float'Max (Sm, 0.0);
         A    : constant Long_Float := Sa / Se;
         B    : constant Long_Float := Mean / Strength;
         D    : Long_Float;
      begin
         case Kind is
            when Goodman | Soderberg_Line =>
               D := A + B;
            when Gerber_Line =>
               declare
                  S : constant Long_Float := Fn.Sqrt (A * A + 4.0 * B * B);
               begin
                  D := (if S = 0.0 then 0.0 else (A + S) / 2.0);
               end;
            when Elliptic_Line =>
               D := Fn.Sqrt (A * A + B * B);
         end case;
         return Safety_Of (D);
      end;
   end Line;

   function Modified_Goodman
     (Sa, Sm, Se, Sut : Long_Float) return Safety_Result is
     (Line (Goodman, Sa, Sm, Se, Sut));

   function Soderberg (Sa, Sm, Se, Sy : Long_Float) return Safety_Result is
     (Line (Soderberg_Line, Sa, Sm, Se, Sy));

   function Gerber (Sa, Sm, Se, Sut : Long_Float) return Safety_Result is
     (Line (Gerber_Line, Sa, Sm, Se, Sut));

   function Elliptic (Sa, Sm, Se, Sy : Long_Float) return Safety_Result is
     (Line (Elliptic_Line, Sa, Sm, Se, Sy));

   function Langer_First_Cycle (Sa, Sm, Sy : Long_Float) return Safety_Result
   is
      Fin : constant Result :=
        Finite ([Sa, Sm, Sy], [N_Sa'Access, N_Sm'Access, N_Sy'Access]);
      Bad : constant Result := Pos (Sy, "sy");
   begin
      if Fin.Status /= Ok then
         return Safety_Fail (Fin);
      elsif Sa < 0.0 then
         return Safety_Fail (Make_Error (Out_Of_Range, "sa"));
      elsif Bad.Status /= Ok then
         return Safety_Fail (Bad);
      end if;
      declare
         T : constant Long_Float := Sa + abs Sm;
      begin
         if T <= 0.0 then
            return (No_Load => True, others => <>);
         end if;
         return (Value => Sy / T, others => <>);
      end;
   end Langer_First_Cycle;

   function Palmgren_Miner_Damage
     (Applied, To_Failure : Checks.Values) return Result
   is
      D : Long_Float := 0.0;
   begin
      if Applied'Length /= To_Failure'Length then
         return Make_Error (Out_Of_Range, "to_failure");
      end if;
      for I in 0 .. Applied'Length - 1 loop
         declare
            N   : constant Long_Float := Applied (Applied'First + I);
            Big : constant Long_Float := To_Failure (To_Failure'First + I);
            Bad : constant Result := Pos (Big, "to_failure");
         begin
            if not Is_Finite (N) then
               return Make_Error (Not_Finite, "applied");
            elsif N < 0.0 then
               return Make_Error (Out_Of_Range, "applied");
            elsif Bad.Status /= Ok then
               return Bad;
            end if;
            D := D + N / Big;
         end;
      end loop;
      return Checks.Finish (D, "applied");
   end Palmgren_Miner_Damage;

end Ricemath_Machdesign.Fatigue;
