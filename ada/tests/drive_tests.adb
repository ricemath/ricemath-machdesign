with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Ricemath_Machdesign;     use Ricemath_Machdesign;
with Ricemath_Machdesign.Drive;
with Ricemath_Machdesign.Fracture;

package body Drive_Tests is

   use AUnit.Assertions;

   Tol : constant Long_Float := 1.0e-12;   --  the tolerance of port_tests

   type Bits is mod 2 ** 64;
   function To_Float is new Ada.Unchecked_Conversion (Bits, Long_Float);

   type Args is array (Positive range <>) of Long_Float;

   function Split (Text : String) return Args is
      Out_Args : Args (1 .. 12);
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

   function Arg (R : Result) return String is (Names.To_String (R.Argument));

   --  The result of a key of the tables, or Known = False.
   function Call (Base : String; A : Args; Known : out Boolean) return Result
   is
      use Drive;
      use Fracture;
      L : Equivalent_Load;
   begin
      Known := True;
      if Base = "shaft_goodman" then
         return Shaft_Diameter_De_Goodman
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8), A (9));
      elsif Base = "shaft_elliptic" then
         return Shaft_Diameter_De_Elliptic
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8), A (9));
      elsif Base = "shaft_safety_goodman" then
         return Shaft_Safety_Factor_De_Goodman
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8), A (9));
      elsif Base = "shaft_safety_elliptic" then
         return Shaft_Safety_Factor_De_Elliptic
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8), A (9));
      elsif Base = "gear_bending" then
         return Gear_Tooth_Bending_Stress (A (1), A (2), A (3), A (4), A (5));
      elsif Base = "gear_contact" then
         return Gear_Tooth_Contact_Stress
           (A (1), A (2), A (3), A (4), A (5), A (6), A (7));
      elsif Base = "elastic" then
         return Elastic_Coefficient (A (1), A (2), A (3), A (4));
      elsif Base = "bearing_load" then
         L := Bearing_Equivalent_Radial_Load (A (1), A (2), A (3), A (4), A (5));
         if L.Status /= Ok then
            return Make_Error (L.Status, Names.To_String (L.Argument));
         end if;
         return Make_Ok (L.Load);
      elsif Base = "bearing_life" then
         return Bearing_L10_Life (A (1), A (2), A (3));
      elsif Base = "bearing_hours" then
         return Bearing_L10_Hours (A (1), A (2), A (3), A (4));
      elsif Base = "notch_factor" then
         return Fatigue_Notch_Factor (A (1), A (2));
      elsif Base = "peterson" then
         return Notch_Sensitivity_Peterson (A (1), A (2));
      elsif Base = "neuber" then
         return Notch_Sensitivity_Neuber (A (1), A (2));
      elsif Base = "intensity" then
         return Mode_I_Stress_Intensity (A (1), A (2), A (3));
      elsif Base = "critical" then
         return Critical_Crack_Length (A (1), A (2), A (3));
      elsif Base = "c_si" then
         return Paris_C_To_SI (A (1), A (2));
      elsif Base = "paris" then
         return Paris_Cycles (A (1), A (2), A (3), A (4), A (5), A (6));
      elsif Base = "sines" then
         return Sines_Criterion (A (1), A (2), A (3), A (4));
      elsif Base = "crossland" then
         return Crossland_Criterion (A (1), A (2), A (3), A (4));
      elsif Base = "sines_beta" then
         return Sines_Beta (A (1));
      elsif Base = "crossland_alpha" then
         return Crossland_Alpha (A (1), A (2));
      end if;
      Known := False;
      return Make_Ok (0.0);
   end Call;

   function Replay_File (Path : String) return Natural is
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
      HT   : constant String := "" & ASCII.HT;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            T1   : constant Natural := Ada.Strings.Fixed.Index (Line, HT);
            T2   : constant Natural :=
              (if T1 = 0 then 0 else Ada.Strings.Fixed.Index (Line, HT, T1 + 1));
            T3   : constant Natural :=
              (if T2 = 0 then 0 else Ada.Strings.Fixed.Index (Line, HT, T2 + 1));
         begin
            if T2 /= 0 then
               declare
                  Key  : constant String := Line (Line'First .. T1 - 1);
                  Last : Natural := Key'Last;
               begin
                  while Key (Last) in '0' .. '9' loop
                     Last := Last - 1;
                  end loop;
                  declare
                     Known : Boolean;
                     R     : constant Result :=
                       Call (Key (Key'First .. Last),
                             Split (Line (T1 + 1 .. T2 - 1)), Known);
                     Want  : constant Long_Float := Long_Float'Value
                       (Line (T2 + 1 .. (if T3 = 0 then Line'Last else T3 - 1)));
                  begin
                     Assert (Known, Key & " has no Ada call");
                     Assert (Succeeded (R), Key & " gave an error");
                     Assert (abs (R.Value - Want) <= Tol * abs Want,
                             Key & " differs from the reference");
                     Rows := Rows + 1;
                  end;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Rows;
   end Replay_File;

   procedure Replay_Drive (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : constant Natural := Replay_File ("../tests/data/mach_drive.tsv");
   begin
      Assert (Rows >= 19, "too few drive rows:" & Natural'Image (Rows));
   end Replay_Drive;

   procedure Replay_Fracture (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : constant Natural :=
        Replay_File ("../tests/data/mach_fracture.tsv");
   begin
      Assert (Rows >= 22, "too few fracture rows:" & Natural'Image (Rows));
   end Replay_Fracture;

   procedure Expect
     (R : Result; S : Status_Kind; Name, Label : String) is
   begin
      Assert (R.Status = S and then Arg (R) = Name,
              Label & " gave " & Status_Kind'Image (R.Status) & " "
              & Arg (R));
   end Expect;

   procedure Invalid_Drive (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Drive;
      Nan : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);
      L   : Equivalent_Load;
   begin
      Expect (Shaft_Diameter_De_Goodman
        (1.0, 0.0, 0.0, 0.0, 2.0e8, 6.0e8, 1.0, 1.0, 0.0),
              Out_Of_Range, "n", "goodman n");
      Expect (Shaft_Diameter_De_Goodman
        (Nan, 0.0, 0.0, 0.0, 2.0e8, 6.0e8, 1.0, 1.0, 2.0),
              Not_Finite, "ma", "goodman ma");
      Expect (Shaft_Diameter_De_Goodman
        (0.0, 0.0, 0.0, 0.0, 2.0e8, 6.0e8, 1.0, 1.0, 2.0),
              Out_Of_Range, "loads", "goodman zero loads");
      Expect (Shaft_Diameter_De_Elliptic
        (1.0, 0.0, 0.0, 0.0, 2.0e8, 0.0, 1.0, 1.0, 2.0),
              Out_Of_Range, "sy", "elliptic sy");
      Expect (Shaft_Safety_Factor_De_Goodman
        (0.0, 1.0, 0.0, 0.0, 0.0, 2.0e8, 6.0e8, 1.0, 1.0),
              Out_Of_Range, "d", "safety goodman d");
      Expect (Shaft_Safety_Factor_De_Elliptic
        (0.03, 1.0, 0.0, 0.0, 0.0, 2.0e8, 6.0e8, 0.0, 1.0),
              Out_Of_Range, "kf", "safety elliptic kf");
      Expect (Gear_Tooth_Bending_Stress (1.0, 0.0, 1.0, 1.0, 1.0),
              Out_Of_Range, "b", "bending b");
      Expect (Gear_Tooth_Contact_Stress
        (1000.0, 0.02, 0.05, 0.1, 2.0, 1.0, 1.0),
              Out_Of_Range, "pressure_angle", "contact angle");
      Expect (Gear_Tooth_Contact_Stress
        (1000.0, 0.02, 0.05, 0.0, 0.35, 1.0, 1.0),
              Out_Of_Range, "d2", "contact d2");
      Expect (Elastic_Coefficient (2.0e11, 0.3, 2.0e11, 0.7),
              Out_Of_Range, "nu2", "elastic nu2");
      L := Bearing_Equivalent_Radial_Load (1000.0, -1.0, 0.5, 1.0, 1.0);
      Assert (L.Status = Out_Of_Range
              and then Names.To_String (L.Argument) = "fa", "load fa");
      L := Bearing_Equivalent_Radial_Load (1000.0, 1.0, 1.5, 1.0, 1.0);
      Assert (L.Status = Ok and then not L.Floored
              and then L.Load = 1.5 * 1000.0 + 1.0, "load formula");
      L := Bearing_Equivalent_Radial_Load (1000.0, 0.0, 0.5, 0.0, 1.0);
      Assert (L.Floored and then L.Load = 1000.0, "load floor");
      Expect (Bearing_L10_Life (5000.0, 0.0, 3.0),
              Out_Of_Range, "p", "life p");
      Expect (Bearing_Exponent (Ball, 5.0),
              Bad_Setting, "bearing_exponent_ball", "exponent ball");
      Expect (Bearing_Exponent (Roller, 2.0),
              Bad_Setting, "bearing_exponent_roller", "exponent roller");
      Expect (Bearing_L10_Life_With (Roller, 5.0, 5000.0, 1000.0),
              Bad_Setting, "bearing_exponent_roller", "life with");
      Expect (Bearing_L10_Hours (5000.0, 1000.0, 3.0, 0.0),
              Out_Of_Range, "speed", "hours speed");
      Expect (Bearing_L10_Hours_With (Ball, 3.0, 5000.0, 1000.0, Nan),
              Not_Finite, "speed", "hours with speed");
      Assert (abs (Bearing_L10_Life_With (Ball, 3.0, 5000.0, 1000.0).Value
                   - 125.0) <= 1.0e-12 * 125.0, "life with value");
   end Invalid_Drive;

   function Const_Y (A : Long_Float) return Long_Float is
      pragma Unreferenced (A);
   begin
      return 1.12;
   end Const_Y;

   function Bad_Y (A : Long_Float) return Long_Float is
      pragma Unreferenced (A);
   begin
      return 0.0;
   end Bad_Y;

   procedure Invalid_Fracture (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fracture;
      Nan : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);
      Plain : Result;
      Geo   : Result;
   begin
      Expect (Fatigue_Notch_Factor (0.5, 0.5), Out_Of_Range, "kt", "kt");
      Expect (Fatigue_Notch_Factor (2.0, 1.5), Out_Of_Range, "q", "q");
      Expect (Notch_Sensitivity_Peterson (0.0, 1.0e-3),
              Out_Of_Range, "r", "peterson r");
      Expect (Notch_Sensitivity_Neuber (1.0e-3, -1.0),
              Out_Of_Range, "rho", "neuber rho");
      Expect (Mode_I_Stress_Intensity (1.0e8, 0.0, 1.12),
              Out_Of_Range, "a", "k1 a");
      Expect (Critical_Crack_Length (Nan, 1.0e8, 1.0),
              Not_Finite, "kic", "critical kic");
      Expect (Paris_C_To_SI (0.0, 3.0), Out_Of_Range, "c", "c_si c");
      Expect (Paris_Cycles (0.01, 0.001, 1.0e8, 1.12, 1.0e-29, 3.0),
              Out_Of_Range, "af", "paris af");
      Expect (Sines_Criterion (-1.0, 0.0, 0.4, 1.5e8),
              Out_Of_Range, "tau_oct_a", "sines first");
      Expect (Sines_Criterion (1.0e8, -1.0e9, 1.0, 1.5e8),
              Out_Of_Range, "loads", "sines loads");
      Expect (Crossland_Criterion (1.0e8, 1.0e8, 0.5, 0.0),
              Out_Of_Range, "beta", "crossland beta");
      Expect (Sines_Beta (0.0), Out_Of_Range, "f", "sines beta");
      Expect (Crossland_Alpha (2.0e8, Nan), Not_Finite, "f", "alpha f");
      --  Geometry form: a constant factor must give the closed form.
      Plain := Paris_Cycles (5.0e-4, 0.02, 8.0e7, 1.12, 1.0e-33, 3.4);
      Geo := Paris_Cycles_With_Geometry
        (5.0e-4, 0.02, 8.0e7, 1.0e-33, 3.4, False, 0.0, 4, Const_Y'Access);
      Assert (Succeeded (Geo), "geometry gave an error");
      Assert (abs (Geo.Value - Plain.Value) <= 1.0e-12 * Plain.Value,
              "geometry form differs from the closed form");
      Expect (Paris_Cycles_With_Geometry
        (5.0e-4, 0.02, 8.0e7, 1.0e-33, 3.4, False, 0.0, 0, Const_Y'Access),
              Out_Of_Range, "intervals", "geometry intervals");
      Expect (Paris_Cycles_With_Geometry
        (5.0e-4, 0.02, 8.0e7, 1.0e-33, 3.4, False, 0.0, 2, Bad_Y'Access),
              Out_Of_Range, "y", "geometry y");
      Expect (Paris_Cycles_With_Geometry
        (5.0e-4, 0.02, 8.0e7, 1.0e-33, 3.4, True, 1.0e6, 2, Const_Y'Access),
              Out_Of_Range, "af", "geometry kic");
   end Invalid_Fracture;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay_Drive'Access, "drive: replay the reference rows");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay_Fracture'Access, "fracture: replay the reference rows");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Invalid_Drive'Access, "drive: invalid inputs give a status");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Invalid_Fracture'Access, "fracture: invalid inputs give a status");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Drive and fracture");
   end Name;

end Drive_Tests;
