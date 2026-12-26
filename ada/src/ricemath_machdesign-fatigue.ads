--  Endurance limit, finite life and fatigue safety factors. SI units (m, Pa).
--  Plain forms only. Stresses in Pa, diameters in m, cycles are counts.
with Ricemath_Machdesign.Checks;
with Ricemath_Machdesign.Settings;

package Ricemath_Machdesign.Fatigue is

   function Endurance_Limit_Estimate (Sut : Long_Float) return Result;
   --  Se' = 0.5 Sut up to 1.4 GPa, 700 MPa above (NASA RP-1123 set). Sut above 0.

   function Endurance_Limit_Estimate_With
     (S : Settings.Settings_Record; Sut : Long_Float) return Result;
   --  The same with the set `endurance_limit` of the settings S
   --  (Bad_Setting for an invalid settings value).

   function Size_Factor (Diameter : Long_Float) return Result;
   --  Bending size factor of a shaft (NASA RP-1123 set). Diameter in m, above 0
   --  and up to 0.25.

   function Surface_Factor (Sut, A, B : Long_Float) return Result;
   --  ka = a (Sut in MPa)^b, at most 1. Sut and A above 0.

   type Factor is record
      Used  : Boolean := False;
      Value : Long_Float := 1.0;   --  above 0, at most 1.5 when used
   end record;

   type Marin_Factors is record
      Surface, Size, Load, Temperature, Reliability, Miscellaneous : Factor;
   end record;

   type Used_List is array (1 .. 6) of Boolean;

   type Marin_Result is record
      Status   : Status_Kind := Ok;
      Value    : Long_Float := 0.0;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      Used     : Used_List := [others => False];
   end record;

   function Marin_Endurance_Limit
     (Se_Prime : Long_Float; Factors : Marin_Factors) return Marin_Result;
   --  Se = Se' times each factor that is used. Used lists the factors in the
   --  order surface, size, load, temperature, reliability, miscellaneous.

   function Basquin_Strength (Cycles, Sut, Se, F : Long_Float) return Result;
   --  Fatigue strength at N cycles, 1e3 to 1e6, on the line a N^b, in Pa.

   type Life_Result is record
      Status     : Status_Kind := Ok;
      Value      : Long_Float := 0.0;   --  cycles to failure
      Argument   : Names.Bounded_String := Names.Null_Bounded_String;
      Reason     : Names.Bounded_String := Names.Null_Bounded_String;
      No_Failure : Boolean := False;    --  Sa below Se: no failure expected
   end record;

   function Basquin_Cycles
     (Sa_Reversed, Sut, Se, F : Long_Float) return Life_Result;
   --  Cycles to failure at a fully reversed stress amplitude.

   type Safety_Result is record
      Status   : Status_Kind := Ok;
      Value    : Long_Float := 0.0;     --  safety factor
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Reason   : Names.Bounded_String := Names.Null_Bounded_String;
      No_Load  : Boolean := False;      --  no load: the factor is infinite
   end record;

   function Modified_Goodman (Sa, Sm, Se, Sut : Long_Float) return Safety_Result;
   function Soderberg (Sa, Sm, Se, Sy : Long_Float) return Safety_Result;
   function Gerber (Sa, Sm, Se, Sut : Long_Float) return Safety_Result;
   function Elliptic (Sa, Sm, Se, Sy : Long_Float) return Safety_Result;
   --  Safety factor n on the line of the name. A mean stress below 0 counts as 0.

   function Langer_First_Cycle (Sa, Sm, Sy : Long_Float) return Safety_Result;
   --  n = Sy / (Sa + |Sm|).

   function Palmgren_Miner_Damage
     (Applied, To_Failure : Checks.Values) return Result;
   --  D = sum of n_i / N_i. Both lists have the same length.

end Ricemath_Machdesign.Fatigue;
