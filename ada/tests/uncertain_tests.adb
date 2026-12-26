with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Ricemath_Machdesign;     use Ricemath_Machdesign;
with Ricemath_Machdesign.Forms; use Ricemath_Machdesign.Forms;
with Ricemath_Machdesign.Uncertain; use Ricemath_Machdesign.Uncertain;

--  The _u and _propagate forms of spring, bolt and stress. The reference rows
--  are the ones that tests/mach_cbs.rs and tests/stress.rs read.
package body Uncertain_Tests is

   use AUnit.Assertions;

   type Bits is mod 2 ** 64;
   function To_Float is new Ada.Unchecked_Conversion (Bits, Long_Float);
   Nan : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);

   function Split (Text : String) return Vector is
      Result_V : Vector (1 .. 9);
      N        : Natural := 0;
      First    : Positive := Text'First;
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ',' then
            N := N + 1;
            Result_V (N) := Long_Float'Value (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result_V (1 .. N);
   end Split;

   --  The _propagate form that the reference key names.
   function Prop (Name : String; V, S : Vector) return Propagated is
   begin
      if Name = "spring_direct_shear_factor" then
         return Helical_Spring_Direct_Shear_Factor_Propagate (V, S);
      elsif Name = "spring_stress" then
         return Helical_Spring_Stress_Propagate (V, S);
      elsif Name = "spring_stress_k" then
         return Helical_Spring_Stress_K_Propagate (V, S);
      elsif Name = "spring_rate" then
         return Helical_Spring_Rate_Propagate (V, S);
      elsif Name = "bolt_stiffness" then
         return Bolt_Stiffness_Propagate (V, S);
      elsif Name = "bolt_torque" then
         return Bolt_Torque_Propagate (V, S);
      elsif Name = "octahedral_shear_stress" then
         return Octahedral_Shear_Stress_Propagate (V, S);
      elsif Name = "von_mises_stress" then
         return Von_Mises_Stress_Propagate (V, S);
      elsif Name = "tresca_stress" then
         return Tresca_Stress_Propagate (V, S);
      elsif Name = "von_mises_safety_factor" then
         return Von_Mises_Safety_Factor_Propagate (V, S);
      elsif Name = "tresca_safety_factor" then
         return Tresca_Safety_Factor_Propagate (V, S);
      elsif Name = "max_normal_stress_safety_factor" then
         return Max_Normal_Stress_Safety_Factor_Propagate (V, S);
      elsif Name = "coulomb_mohr_safety_factor" then
         return Coulomb_Mohr_Safety_Factor_Propagate (V, S);
      elsif Name = "modified_mohr_safety_factor" then
         return Modified_Mohr_Safety_Factor_Propagate (V, S);
      elsif Name = "modified_goodman" then
         return Modified_Goodman_Propagate (V, S);
      elsif Name = "soderberg" then
         return Soderberg_Propagate (V, S);
      elsif Name = "gerber" then
         return Gerber_Propagate (V, S);
      elsif Name = "elliptic" then
         return Elliptic_Propagate (V, S);
      elsif Name = "langer_first_cycle" then
         return Langer_First_Cycle_Propagate (V, S);
      elsif Name = "surface_factor" then
         return Surface_Factor_Propagate (V, S);
      elsif Name = "basquin_strength" then
         return Basquin_Strength_Propagate (V, S);
      elsif Name = "basquin_cycles" then
         return Basquin_Cycles_Propagate (V, S);
      elsif Name = "notch_factor" then
         return Fatigue_Notch_Factor_Propagate (V, S);
      elsif Name = "peterson" then
         return Notch_Sensitivity_Peterson_Propagate (V, S);
      elsif Name = "neuber" then
         return Notch_Sensitivity_Neuber_Propagate (V, S);
      elsif Name = "intensity" then
         return Mode_I_Stress_Intensity_Propagate (V, S);
      elsif Name = "critical" then
         return Critical_Crack_Length_Propagate (V, S);
      elsif Name = "c_si" then
         return Paris_C_To_SI_Propagate (V, S);
      elsif Name = "paris" then
         return Paris_Cycles_Propagate (V, S);
      elsif Name = "sines" then
         return Sines_Criterion_Propagate (V, S);
      elsif Name = "crossland" then
         return Crossland_Criterion_Propagate (V, S);
      elsif Name = "sines_beta" then
         return Sines_Beta_Propagate (V, S);
      elsif Name = "crossland_alpha" then
         return Crossland_Alpha_Propagate (V, S);
      elsif Name = "shaft_goodman" then
         return Shaft_Diameter_De_Goodman_Propagate (V, S);
      elsif Name = "shaft_elliptic" then
         return Shaft_Diameter_De_Elliptic_Propagate (V, S);
      elsif Name = "shaft_safety_goodman" then
         return Shaft_Safety_Factor_De_Goodman_Propagate (V, S);
      elsif Name = "shaft_safety_elliptic" then
         return Shaft_Safety_Factor_De_Elliptic_Propagate (V, S);
      elsif Name = "gear_bending" then
         return Gear_Tooth_Bending_Stress_Propagate (V, S);
      elsif Name = "gear_contact" then
         return Gear_Tooth_Contact_Stress_Propagate (V, S);
      elsif Name = "elastic" then
         return Elastic_Coefficient_Propagate (V, S);
      elsif Name = "bearing_load" then
         return Bearing_Equivalent_Radial_Load_Propagate (V, S);
      elsif Name = "bearing_life" then
         return Bearing_L10_Life_Propagate (V, S);
      elsif Name = "bearing_hours" then
         return Bearing_L10_Hours_Propagate (V, S);
      elsif Name = "rect_rn" then
         return Neutral_Radius_Rectangle_Propagate (V, S);
      elsif Name = "circle_rn" then
         return Neutral_Radius_Circle_Propagate (V, S);
      elsif Name = "trap_rn" then
         return Neutral_Radius_Trapezoid_Propagate (V, S);
      elsif Name = "t_rn" then
         return Neutral_Radius_T_Section_Propagate (V, S);
      elsif Name = "rect_e" then
         return Curved_Beam_Eccentricity_Rectangle_Propagate (V, S);
      elsif Name = "circle_e" then
         return Curved_Beam_Eccentricity_Circle_Propagate (V, S);
      elsif Name = "fit_p" then
         return Interference_Fit_Pressure_Propagate (V, S);
      elsif Name = "screw_raise" then
         return Power_Screw_Raise_Torque_Propagate (V, S);
      elsif Name = "screw_lower" then
         return Power_Screw_Lower_Torque_Propagate (V, S);
      elsif Name = "screw_eff" then
         return Power_Screw_Efficiency_Propagate (V, S);
      elsif Name = "clutch_wear" then
         return Clutch_Torque_Uniform_Wear_Propagate (V, S);
      elsif Name = "clutch_pressure" then
         return Clutch_Torque_Uniform_Pressure_Propagate (V, S);
      end if;
      return (Output => (Status => Bad_Setting, others => <>), others => <>);
   end Prop;

   --  True when the key (without its number) is a function of this test.
   function Known (Name : String) return Boolean is
     (Prop (Name, [1.0], [0.0]).Output.Status /= Bad_Setting);

   --  Replay the gradient rows of one reference file, with the tolerance of
   --  the Rust test: 1e-9 of the largest entry (stress), 1e-8 of each entry
   --  (mach_cbs). The standard deviation is checked against the gradient too.
   procedure Replay
     (File_Name : String; Per_Entry : Boolean; Rows : in out Natural;
      Fatigue : Boolean := False)
   is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, File_Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            T1   : constant Natural := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT);
            T2   : constant Natural :=
              (if T1 = 0 then 0 else Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T1 + 1));
            T3   : constant Natural :=
              (if T2 = 0 then 0 else Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T2 + 1));
         begin
            if T3 /= 0 and then Line (T3 + 1 .. Line'Last) /= "-"
              and then Ada.Strings.Fixed.Index (Line, "inf") = 0
              and then Known (Line (Line'First .. T1 - 2))
            then
               declare
                  Key  : constant String := Line (Line'First .. T1 - 1);
                  Name : constant String := Key (Key'First .. Key'Last - 1);
                  X    : constant Vector := Split (Line (T1 + 1 .. T2 - 1));
                  Want : constant Long_Float := Long_Float'Value (Line (T2 + 1 .. T3 - 1));
                  Grad : constant Vector := Split (Line (T3 + 1 .. Line'Last));
                  U    : Vector (X'Range);
                  Scale, Var_Sum : Long_Float := 0.0;
               begin
                  for I in X'Range loop
                     U (I) := 0.01 * abs X (I);
                  end loop;
                  declare
                     P : constant Propagated := Prop (Name, X, U);
                  begin
                     if P.Output.Status /= Ok and then P.Output.Status = Bad_Setting then
                        null;  --  a key of another module
                     else
                        Assert (P.Output.Status = Ok, Key & " gave an error");
                        Assert (abs (P.Output.Value - Want) <= 1.0e-12 * abs Want,
                                Key & " value differs");
                        for I in Grad'Range loop
                           Scale := Long_Float'Max (Scale, abs Grad (I));
                        end loop;
                        for I in Grad'Range loop
                           --  As tests/fatigue.rs: an entry that is exactly 0 can come out as
                           --  a rounding residue, and an input that is 0 is a kink of the
                           --  central difference of the oracle (its entry is not compared).
                           Assert
                             (abs (P.Gradient (I) - Grad (I))
                              <= (if Fatigue and then abs Grad (I) < 1.0e-14 * abs Want
                                  then 1.0e-12 * abs Want
                                  elsif Fatigue and then X (I) = 0.0 then abs P.Gradient (I) + abs Grad (I)
                                  elsif Per_Entry and then abs Grad (I) >= 1.0e-12 * Scale
                                  then 1.0e-8 * abs Grad (I) else 1.0e-9 * Scale),
                              Key & " gradient" & Integer'Image (I));
                           Var_Sum := Var_Sum + (Grad (I) * U (I)) ** 2;
                        end loop;
                        Assert (abs (P.Output.Std_Dev
                                     - Ada.Numerics.Long_Elementary_Functions.Sqrt (Var_Sum))
                                <= 1.0e-8 * P.Output.Std_Dev,
                                Key & " std_dev differs from the gradient");
                        Rows := Rows + 1;
                     end if;
                  end;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Replay;

   procedure Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : Natural := 0;
   begin
      Replay ("../tests/data/mach_cbs.tsv", True, Rows);
      Assert (Rows = 8, "reference rows read:" & Natural'Image (Rows));
      Replay ("../tests/data/stress.tsv", False, Rows);
      Assert (Rows = 38, "too few reference rows were read");
      --  The functions of fatigue and fracture (tests/fatigue.rs, tests/mach_fracture.rs).
      Replay ("../tests/data/fatigue.tsv", False, Rows, Fatigue => True);
      Assert (Rows = 38 + 22, "fatigue reference rows read:" & Natural'Image (Rows));
      Replay ("../tests/data/mach_fracture.tsv", True, Rows);
      Assert (Rows = 38 + 22 + 24, "fracture reference rows read:" & Natural'Image (Rows));
      --  The functions of drive and joint (tests/mach_drive.rs, tests/mach_joint.rs).
      Replay ("../tests/data/mach_drive.tsv", True, Rows);
      Assert (Rows = 38 + 22 + 24 + 19, "drive reference rows read:" & Natural'Image (Rows));
      Replay ("../tests/data/mach_joint.tsv", True, Rows);
      Assert (Rows = 38 + 22 + 24 + 19 + 22, "joint reference rows read:" & Natural'Image (Rows));
   end Reference;

   --  One invalid input for each function: the status and the argument.
   procedure Check_Invalid
     (Name : String; V : Vector; S : Uncertain_Status; Arg : String)
   is
      P : constant Propagated := Prop (Name, V, [1 .. V'Length => 0.0]);
   begin
      Assert (P.Output.Status = S, Name & ": status");
      Assert (Texts.To_String (P.Output.Argument) = Arg, Name & ": argument");
   end Check_Invalid;

   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Invalid ("spring_direct_shear_factor", [0.0], Out_Of_Range, "c");
      Check_Invalid ("spring_stress", [100.0, 0.016, 0.0], Out_Of_Range, "d");
      Check_Invalid ("spring_stress_k", [100.0, 0.016, 0.002, -1.0], Out_Of_Range, "k");
      Check_Invalid ("spring_rate", [80.0e9, 0.002, 0.016, 0.0], Out_Of_Range, "na");
      Check_Invalid ("bolt_stiffness", [1.0e-4, 1.0e-4, 200.0e9, 0.0, 0.0], Out_Of_Range, "l_t");
      Check_Invalid ("bolt_torque", [0.0, 0.01, 1.0e4], Out_Of_Range, "k");
      Check_Invalid ("octahedral_shear_stress", [Nan, 1.0, 2.0], Not_Finite, "sigma_1");
      Check_Invalid ("von_mises_stress", [1.0, 1.0, 1.0, 1.0, Nan, 1.0], Not_Finite, "yz");
      Check_Invalid ("tresca_stress", [1.0, Nan, 3.0], Not_Finite, "sigma_2");
      Check_Invalid ("von_mises_safety_factor", [1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 0.0],
                     Out_Of_Range, "sy");
      Check_Invalid ("tresca_safety_factor", [1.0, 2.0, 3.0, -1.0], Out_Of_Range, "sy");
      Check_Invalid ("max_normal_stress_safety_factor", [1.0e8, -9.0e7, 0.0, 8.0e8],
                     Out_Of_Range, "sut");
      Check_Invalid ("coulomb_mohr_safety_factor", [1.0e8, -9.0e7, 2.0e8, -1.0],
                     Out_Of_Range, "suc");
      Check_Invalid ("modified_mohr_safety_factor", [1.0e8, -9.0e7, 8.0e8, 2.0e8],
                     Out_Of_Range, "suc");
      Check_Invalid ("modified_goodman", [-1.0, 0.0, 2.0e8, 6.0e8], Out_Of_Range, "sa");
      Check_Invalid ("soderberg", [1.0e8, 0.0, 2.0e8, 0.0], Out_Of_Range, "strength");
      Check_Invalid ("gerber", [1.0e8, 0.0, 0.0, 6.0e8], Out_Of_Range, "se");
      Check_Invalid ("elliptic", [1.0e8, Nan, 2.0e8, 4.5e8], Not_Finite, "sm");
      Check_Invalid ("langer_first_cycle", [1.0e8, 1.0e8, 0.0], Out_Of_Range, "sy");
      Check_Invalid ("surface_factor", [0.0, 4.5, -0.265], Out_Of_Range, "sut");
      Check_Invalid ("basquin_strength", [1.0e7, 6.0e8, 2.0e8, 0.9], Out_Of_Range, "cycles");
      Check_Invalid ("basquin_cycles", [5.4e8, 6.0e8, 2.0e8, 0.4], Out_Of_Range, "f");
      Check_Invalid ("notch_factor", [0.5, 0.5], Out_Of_Range, "kt");
      Check_Invalid ("peterson", [0.0, 0.001], Out_Of_Range, "r");
      Check_Invalid ("neuber", [0.002, -1.0], Out_Of_Range, "rho");
      Check_Invalid ("intensity", [1.0e8, 0.0, 1.1], Out_Of_Range, "a");
      Check_Invalid ("critical", [Nan, 1.0e8, 1.1], Not_Finite, "kic");
      Check_Invalid ("c_si", [0.0, 3.0], Out_Of_Range, "c");
      Check_Invalid ("paris", [0.01, 0.005, 1.0e8, 1.1, 1.0e-11, 3.0], Out_Of_Range, "af");
      Check_Invalid ("sines", [1.0e7, 1.0e8, 0.3, 0.0], Out_Of_Range, "beta");
      Check_Invalid ("crossland", [-1.0, 1.0e8, 0.3, 1.0e8], Out_Of_Range, "sqrt_j2_a");
      Check_Invalid ("sines_beta", [0.0], Out_Of_Range, "f");
      Check_Invalid ("crossland_alpha", [1.0e8, 0.0], Out_Of_Range, "f");
      Check_Invalid ("shaft_goodman", [1.0, 0.0, 0.0, 0.0, 2.0e8, 6.0e8, 1.8, 1.4, 0.0], Out_Of_Range, "n");
      Check_Invalid ("shaft_elliptic", [0.0, 0.0, 0.0, 0.0, 2.0e8, 4.5e8, 1.8, 1.4, 2.0], Out_Of_Range, "loads");
      Check_Invalid ("shaft_safety_goodman", [0.0, 1.0, 0.0, 0.0, 1.0, 2.0e8, 6.0e8, 1.8, 1.4], Out_Of_Range, "d");
      Check_Invalid ("shaft_safety_elliptic", [0.03, 1.0, 0.0, 0.0, 1.0, 2.0e8, Nan, 1.8, 1.4], Not_Finite, "sy");
      Check_Invalid ("gear_bending", [1000.0, 0.02, 0.0, 0.3, 1.0], Out_Of_Range, "m");
      Check_Invalid ("gear_contact", [1000.0, 0.02, 0.05, 0.1, 2.0, 190.0e3, 1.0], Out_Of_Range, "pressure_angle");
      Check_Invalid ("elastic", [2.0e11, 0.3, 2.0e11, 0.6], Out_Of_Range, "nu2");
      Check_Invalid ("bearing_load", [-1.0, 0.0, 0.56, 1.5, 1.0], Out_Of_Range, "fr");
      Check_Invalid ("bearing_life", [1.0e4, 0.0, 3.0], Out_Of_Range, "p");
      Check_Invalid ("bearing_hours", [1.0e4, 2.0e3, 3.0, 0.0], Out_Of_Range, "speed");
      Check_Invalid ("rect_rn", [0.05, 0.0], Out_Of_Range, "h");
      Check_Invalid ("circle_rn", [0.05, 0.05], Out_Of_Range, "radius");
      Check_Invalid ("trap_rn", [0.05, 0.02, 0.0, 0.0], Out_Of_Range, "b_i");
      Check_Invalid ("t_rn", [0.05, 0.03, 0.01, 0.0, 0.02], Out_Of_Range, "web_thickness");
      Check_Invalid ("rect_e", [Nan, 0.02], Not_Finite, "r_i");
      Check_Invalid ("circle_e", [0.05, 0.06], Out_Of_Range, "radius");
      Check_Invalid ("fit_p", [1.0e-5, 0.02, 0.03, 0.04, 2.0e11, 0.3, 2.0e11, 0.3], Out_Of_Range, "r_i");
      Check_Invalid ("screw_raise", [1.0e4, 0.03, 0.005, 0.15, 1.6, 0.1, 0.05], Out_Of_Range, "alpha");
      Check_Invalid ("screw_lower", [1.0e4, 0.03, 0.005, -0.1, 0.0, 0.1, 0.05], Out_Of_Range, "mu");
      Check_Invalid ("screw_eff", [1.0e4, 0.005, 0.0], Out_Of_Range, "torque");
      Check_Invalid ("clutch_wear", [2.0, 0.3, 1.0e3, 0.1, 0.05], Out_Of_Range, "r_i");
      Check_Invalid ("clutch_pressure", [0.0, 0.3, 1.0e3, 0.05, 0.1], Out_Of_Range, "faces");
      --  No failure expected is unavailable; a range edge gives a warning.
      Assert (Basquin_Cycles_Propagate ([1.5e8, 6.0e8, 2.0e8, 0.9], [0.0, 0.0, 0.0, 0.0])
                .Output.Status = Unavailable, "no failure expected");
      Assert (Basquin_Strength_U
                ((1500.0, 300.0), Exact (6.0e8), Exact (2.0e8), Exact (0.9)).Warning
              = Near_Limit, "range edge warning");
      --  A negative standard deviation, a wrong correlation matrix, no load.
      Assert (Bolt_Torque_Propagate ([0.2, 0.01, 1.0e4], [0.0, -1.0, 0.0]).Output.Status
              = Bad_Std_Dev, "negative std_dev");
      Assert (Bolt_Torque_Propagate
                ([0.2, 0.01, 1.0e4], [0.1, 0.1, 0.1],
                 [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]]).Output.Status
              = Bad_Correlation, "correlation not symmetric");
      Assert (Tresca_Safety_Factor_Propagate ([5.0, 5.0, 5.0, 3.0e8],
                                              [0.0, 0.0, 0.0, 0.0]).Output.Status
              = Unavailable, "no load is unavailable");
   end Invalid;

   --  _U equals the plain call with independent inputs; full correlation adds
   --  the standard deviations; a seam gives a warning.
   procedure Forms_Agree (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      U : constant Uncertain_Result :=
        Bolt_Torque_U ((0.2, 0.02), (0.01, 0.001), Exact (1.0e4));
      P : constant Propagated :=
        Bolt_Torque_Propagate
          ([0.2, 0.01, 1.0e4], [0.02, 0.001, 0.0],
           [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      W : constant Uncertain_Result :=
        Coulomb_Mohr_Safety_Factor_U
          ((1.0e8, 1.0e6), (1.0e6, 1.0e6), Exact (2.0e8), Exact (8.0e8));
   begin
      Assert (U.Status = Ok and then abs (U.Value - 20.0) < 1.0e-12, "torque value");
      --  T = K d F: dT = d F dK + K F dd, with relative parts 0.1 and 0.1.
      Assert (abs (U.Std_Dev - 20.0 * Ada.Numerics.Long_Elementary_Functions.Sqrt (0.02))
              < 1.0e-9, "independent std_dev");
      Assert (abs (P.Output.Std_Dev - 20.0 * 0.2) < 1.0e-9, "correlated std_dev");
      Assert (W.Status = Ok and then W.Warning = Near_Limit, "seam gives a warning");
      --  r_i = r_o works, as in tests/mach_joint.rs (only the value is compared there).
      Assert (abs (Clutch_Torque_Uniform_Pressure_U
                     (Exact (2.0), Exact (0.3), Exact (1000.0), Exact (0.1), Exact (0.1)).Value
                   - 60.0) <= 1.0e-13 * 60.0, "equal radii");
   end Forms_Agree;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Reference'Access, "uncertain: replay reference gradients");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Invalid'Access, "uncertain: invalid inputs give a status");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Forms_Agree'Access, "uncertain: _u and correlation");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Uncertain");
   end Name;

end Uncertain_Tests;
