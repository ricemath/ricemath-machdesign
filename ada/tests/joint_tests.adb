with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Ricemath_Machdesign;     use Ricemath_Machdesign;
with Ricemath_Machdesign.Joint;

package body Joint_Tests is

   use AUnit.Assertions;

   Reference : constant String := "../tests/data/mach_joint.tsv";
   Tol       : constant Long_Float := 1.0e-12;

   type Bits is mod 2 ** 64;
   function To_Float is new Ada.Unchecked_Conversion (Bits, Long_Float);

   type Args is array (Positive range <>) of Long_Float;

   function Split (Text : String) return Args is
      Out_Args : Args (1 .. 40);
      N        : Natural := 0;
      First    : Positive := Text'First;
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ',' then
            N := N + 1;
            Out_Args (N) := Long_Float'Value (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Out_Args (1 .. N);
   end Split;

   function Fit_Row (Base : String; A : Args) return Result is
      use Joint;
      S : constant Fit_Stresses_Result := Interference_Fit_Stresses
        (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8));
   begin
      if S.Status /= Ok then
         return Make_Error (S.Status, Names.To_String (S.Argument));
      end if;
      return Make_Ok
        (if Base = "fit_s0" then S.Pressure
         elsif Base = "fit_s1" then S.Hub_Contact_Hoop
         elsif Base = "fit_s2" then S.Hub_Outer_Hoop
         elsif Base = "fit_s3" then S.Shaft_Contact_Hoop
         else S.Shaft_Bore_Hoop);
   end Fit_Row;

   function Weld_Row (A : Args) return Result is
      use Joint;
      N : constant Natural := (A'Length - 6) / 5;
      W : Weld_Array (1 .. N);
      G : Weld_Group_Result;
   begin
      for I in 1 .. N loop
         W (I) := (X1 => A (6 + 5 * I - 4), Y1 => A (6 + 5 * I - 3),
                   X2 => A (6 + 5 * I - 2), Y2 => A (6 + 5 * I - 1),
                   Leg => A (6 + 5 * I));
      end loop;
      G := Fillet_Weld_Group_Stress
        (W, [A (1), A (2), A (3)], [A (4), A (5)], A (6));
      if G.Status /= Ok then
         return Make_Error (G.Status, Names.To_String (G.Argument));
      end if;
      return Make_Ok (G.Max_Stress);
   end Weld_Row;

   --  The value of a reference key for the given arguments.
   function Call (Base : String; A : Args; Known : out Boolean) return Result
   is
      use Joint;
      C  : Curved_Beam_Stress_Result;
      Cp : Fit_Capacity_Result;
   begin
      Known := True;
      if Base in "curved_inner" | "curved_outer" then
         C := Curved_Beam_Stress
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7));
         return (if C.Status /= Ok
                 then Make_Error (C.Status, Names.To_String (C.Argument))
                 else Make_Ok (if Base = "curved_inner" then C.Inner
                               else C.Outer));
      elsif Base = "rect_rn" then
         return Neutral_Radius_Rectangle (A (1), A (2));
      elsif Base = "circle_rn" then
         return Neutral_Radius_Circle (A (1), A (2));
      elsif Base = "trap_rn" then
         return Neutral_Radius_Trapezoid (A (1), A (2), A (3), A (4));
      elsif Base = "t_rn" then
         return Neutral_Radius_T_Section (A (1), A (2), A (3), A (4), A (5));
      elsif Base = "rect_e" then
         return Curved_Beam_Eccentricity_Rectangle (A (1), A (2));
      elsif Base = "circle_e" then
         return Curved_Beam_Eccentricity_Circle (A (1), A (2));
      elsif Base = "fit_p" then
         return Interference_Fit_Pressure
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8));
      elsif Base'Length = 6 and then Base (Base'First .. Base'First + 4)
                                      = "fit_s"
      then
         return Fit_Row (Base, A);
      elsif Base in "cap0" | "cap1" then
         Cp := Interference_Fit_Capacity (A (1), A (2), A (3), A (4));
         return (if Cp.Status /= Ok
                 then Make_Error (Cp.Status, Names.To_String (Cp.Argument))
                 else Make_Ok (if Base = "cap0" then Cp.Axial_Force
                               else Cp.Torque));
      elsif Base = "weld" then
         return Weld_Row (A);
      elsif Base = "screw_raise" then
         return Power_Screw_Raise_Torque
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7));
      elsif Base = "screw_lower" then
         return Power_Screw_Lower_Torque
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7));
      elsif Base = "screw_eff" then
         return Power_Screw_Efficiency (A (1), A (2), A (3));
      elsif Base = "clutch_wear" then
         return Clutch_Torque_Uniform_Wear (A (1), A (2), A (3), A (4), A (5));
      elsif Base in "clutch_pressure" | "clutch_pressure_equal" then
         return Clutch_Torque_Uniform_Pressure
           (A (1), A (2), A (3), A (4), A (5));
      end if;
      Known := False;
      return Make_Ok (0.0);
   end Call;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            T1   : constant Natural := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT);
            T2   : constant Natural :=
              (if T1 = 0 then 0
               else Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T1 + 1));
            T3   : constant Natural :=
              (if T2 = 0 then 0
               else Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T2 + 1));
         begin
            if T2 /= 0 then
               declare
                  Key   : constant String := Line (Line'First .. T1 - 1);
                  Base  : constant String := Key (Key'First .. Key'Last - 1);
                  Last  : constant Natural :=
                    (if T3 = 0 then Line'Last else T3 - 1);
                  Known : Boolean;
                  R     : constant Result :=
                    Call (Base, Split (Line (T1 + 1 .. T2 - 1)), Known);
               begin
                  if Known then
                     declare
                        Want : constant Long_Float :=
                          Long_Float'Value (Line (T2 + 1 .. Last));
                     begin
                        Assert (Succeeded (R), Key & " gave an error");
                        Assert (abs (R.Value - Want) <= Tol * abs Want,
                                Key & " differs from the reference");
                        Rows := Rows + 1;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 45, "too few reference rows were read:" & Natural'Image (Rows));
   end Replay;

   --  The self-locking test follows from its definition.
   procedure Self_Locking (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Joint;
   begin
      --  mu pi d / cos alpha = 0.12 pi 0.023 = 0.00867 above the lead 0.004
      Assert (Power_Screw_Self_Locking (0.023, 0.004, 0.12, 0.0).Locked,
              "locked");
      Assert (not Power_Screw_Self_Locking (0.023, 0.004, 0.01, 0.0).Locked,
              "not locked");
   end Self_Locking;

   function Arg (R : Result) return String is (Names.To_String (R.Argument));

   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Joint;
      Nan : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);
      R   : Result;
      C   : Curved_Beam_Stress_Result;
      F   : Fit_Stresses_Result;
      Cp  : Fit_Capacity_Result;
      G   : Weld_Group_Result;
      L   : Lock_Result;
      One : constant Weld_Array := [(0.0, 0.0, 0.1, 0.0, 0.006)];
   begin
      C := Curved_Beam_Stress (1.0, 0.0, 0.0, 0.06, 0.001, 0.05, 0.07);
      Assert (C.Status = Out_Of_Range and then Names.To_String (C.Argument)
              = "area", "stress area");
      C := Curved_Beam_Stress (1.0, 0.0, 1.0e-4, 0.06, 0.07, 0.05, 0.07);
      Assert (C.Status = Out_Of_Range and then Names.To_String (C.Argument)
              = "e", "stress e");
      R := Neutral_Radius_Rectangle (0.0, 0.02);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "r_i", "rect rn");
      R := Neutral_Radius_Circle (0.05, 0.05);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "radius", "circle rn");
      R := Neutral_Radius_Trapezoid (0.05, 0.02, 0.0, 0.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "b_i", "trap rn");
      R := Neutral_Radius_T_Section (0.05, 0.03, 0.005, 0.0, 0.02);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "web_thickness",
              "t rn");
      R := Curved_Beam_Eccentricity_Rectangle (0.05, Nan);
      Assert (R.Status = Not_Finite and then Arg (R) = "h", "rect e");
      R := Curved_Beam_Eccentricity_Circle (0.05, 0.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "radius", "circle e");
      R := Interference_Fit_Pressure
        (2.0e-5, 0.025, 0.03, 0.05, 2.0e11, 0.3, 2.0e11, 0.3);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "r_i", "fit p");
      F := Interference_Fit_Stresses
        (2.0e-5, 0.025, 0.0, 0.05, 2.0e11, 0.7, 2.0e11, 0.3);
      Assert (F.Status = Out_Of_Range and then Names.To_String (F.Argument)
              = "nu_i", "fit s");
      Cp := Interference_Fit_Capacity (6.0e7, -0.1, 0.025, 0.04);
      Assert (Cp.Status = Out_Of_Range and then Names.To_String (Cp.Argument)
              = "mu", "capacity");
      G := Fillet_Weld_Group_Stress (One, [0.0, 0.0, 0.0], [5.0, 0.0], 0.0);
      Assert (G.Status = Out_Of_Range and then Names.To_String (G.Argument)
              = "moment", "weld moment");
      G := Fillet_Weld_Group_Stress (One (1 .. 0), [0.0, 0.0, 0.0],
                                     [0.0, 0.0], 0.0);
      Assert (G.Status = Out_Of_Range and then Names.To_String (G.Argument)
              = "welds", "weld none");
      R := Power_Screw_Raise_Torque (5000.0, 0.023, 0.004, 0.12, 1.6, 0.0, 0.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "alpha", "raise");
      R := Power_Screw_Lower_Torque (0.0, 0.023, 0.004, 0.12, 0.0, 0.0, 0.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "force", "lower");
      R := Power_Screw_Efficiency (5000.0, 0.004, 0.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "torque", "eff");
      L := Power_Screw_Self_Locking (0.023, 0.0, 0.12, 0.0);
      Assert (L.Status = Out_Of_Range and then Names.To_String (L.Argument)
              = "lead", "locking");
      R := Clutch_Torque_Uniform_Wear (2.0, 0.3, 1000.0, 0.1, 0.05);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "r_i", "wear");
      R := Clutch_Torque_Uniform_Pressure (2.0, Nan, 1000.0, 0.05, 0.1);
      Assert (R.Status = Not_Finite and then Arg (R) = "mu", "pressure");
   end Invalid;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "joint: replay of tests/data/mach_joint.tsv");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Self_Locking'Access, "joint: self-locking screw");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Invalid'Access, "joint: invalid inputs give a status");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Joint");
   end Name;

end Joint_Tests;
