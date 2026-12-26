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
      Result_V : Vector (1 .. 8);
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
      end if;
      return (Output => (Status => Bad_Setting, others => <>), others => <>);
   end Prop;

   --  True when the key (without its number) is a function of this test.
   function Known (Name : String) return Boolean is
     (Prop (Name, [1.0], [0.0]).Output.Status /= Bad_Setting);

   --  Replay the gradient rows of one reference file, with the tolerance of
   --  the Rust test: 1e-9 of the largest entry (stress), 1e-8 of each entry
   --  (mach_cbs). The standard deviation is checked against the gradient too.
   procedure Replay (File_Name : String; Per_Entry : Boolean; Rows : in out Natural)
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
                           Assert
                             (abs (P.Gradient (I) - Grad (I))
                              <= (if Per_Entry and then abs Grad (I) >= 1.0e-12 * Scale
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
