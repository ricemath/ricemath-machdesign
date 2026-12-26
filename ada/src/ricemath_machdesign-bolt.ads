--  Bolted joints. SI units (m, m^2, N, N/m, Pa).
with Ricemath_Machdesign.Settings;

package Ricemath_Machdesign.Bolt is

   Max_Layers : constant := 8;

   type Layer is record
      Thickness : Long_Float;  --  m
      E         : Long_Float;  --  Pa
   end record;
   type Layer_Array is array (Positive range <>) of Layer;

   type Joint_Result is record
      Status            : Status_Kind := Ok;
      Argument          : Names.Bounded_String := Names.Null_Bounded_String;
      Reason            : Names.Bounded_String := Names.Null_Bounded_String;
      C                 : Long_Float := 0.0;
      Separation_Factor : Long_Float := 0.0;
      Bolt_Stress       : Long_Float := 0.0;
      Proof_Factor      : Long_Float := 0.0;
      Load_Factor       : Long_Float := 0.0;
   end record;

   function Bolt_Stiffness
     (Ad, A_T, E, L_T, L_D : Long_Float) return Result;
   --  kb = Ad A_T E / (Ad l_t + A_T l_d), in N/m. Ad is the area of the
   --  unthreaded part, A_T the area of the threaded part, in m^2.

   function Clamped_Member_Stiffness
     (D, D_W : Long_Float; Layers : Layer_Array) return Result;
   --  Stiffness of the clamped layers (pressure cones with the default half
   --  angle), in N/m. D is the bolt diameter, D_W the washer diameter, in m.

   function Clamped_Member_Stiffness_With
     (Cone_Half_Angle : Long_Float;
      D, D_W          : Long_Float;
      Layers          : Layer_Array) return Result;
   --  The same with a given cone half angle in rad (Bad_Setting outside the
   --  range of spec/settings.tsv).

   function Clamped_Member_Stiffness_With
     (S : Settings.Settings_Record;
      D, D_W : Long_Float;
      Layers : Layer_Array) return Result;
   --  The same with the cone half angle of the settings S (Bad_Setting for
   --  an invalid settings value).

   function Bolted_Joint
     (Kb, Km, Fi, P, A_T, Sp : Long_Float; N_Bolts : Natural)
      return Joint_Result;
   --  C = kb / (kb + km); the factors of separation, proof and load.

   function Bolt_Torque (K, D, Force : Long_Float) return Result;
   --  T = K d F, in N m.

end Ricemath_Machdesign.Bolt;
