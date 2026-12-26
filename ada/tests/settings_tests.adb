with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Ricemath_Machdesign;          use Ricemath_Machdesign;
with Ricemath_Machdesign.Bolt;
with Ricemath_Machdesign.Defaults;
with Ricemath_Machdesign.Drive;
with Ricemath_Machdesign.Fatigue;
with Ricemath_Machdesign.Settings; use Ricemath_Machdesign.Settings;

package body Settings_Tests is

   use AUnit.Assertions;

   Cases_File : constant String := "../spec/config_cases.tsv";
   Const_File : constant String := "../spec/constants.tsv";
   LF : constant Character := ASCII.LF;
   type Bits is mod 2 ** 64;
   function To_Float is new Ada.Unchecked_Conversion (Bits, Long_Float);
   Nan : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);
   Layers : constant Bolt.Layer_Array := [(0.02, 2.0e11), (0.03, 1.0e11)];

   function Near (A, B : Long_Float) return Boolean is
     (A = B or else abs (A - B) <= 1.0e-15 * abs B);

   --  Text of a case: \n, \r and \t are the only escapes.
   function Unescape (T : String) return String is
      R : Unbounded_String;
      I : Positive := T'First;
   begin
      while I <= T'Last loop
         if T (I) = '\' and then I < T'Last then
            case T (I + 1) is
               when 'n' => Append (R, ASCII.LF);
               when 'r' => Append (R, ASCII.CR);
               when 't' => Append (R, ASCII.HT);
               when others => Append (R, T (I .. I + 1));
            end case;
            I := I + 2;
         else
            Append (R, T (I));
            I := I + 1;
         end if;
      end loop;
      return To_String (R);
   end Unescape;

   --  The kind name of a case file ("UnknownKey") as an Error_Kind.
   function Kind_Of (Name : String) return Error_Kind is
   begin
      for K in Error_Kind loop
         declare
            Img : constant String := Error_Kind'Image (K);
            Flat : constant String (1 .. Img'Length) := Img;
            Out_Text : Unbounded_String;
         begin
            for C of Flat loop
               if C /= '_' then
                  Append (Out_Text, C);
               end if;
            end loop;
            if Ada.Characters.Handling.To_Lower (To_String (Out_Text))
              = Ada.Characters.Handling.To_Lower (Name)
            then
               return K;
            end if;
         end;
      end loop;
      raise Constraint_Error with "unknown kind " & Name;
   end Kind_Of;

   --  Split a line at tabs.
   type Fields is array (1 .. 6) of Unbounded_String;
   procedure Split_Tabs (Line : String; F : out Fields; N : out Natural) is
      First : Positive := Line'First;
   begin
      N := 0;
      F := [others => Null_Unbounded_String];
      for I in Line'First .. Line'Last + 1 loop
         if I > Line'Last or else Line (I) = ASCII.HT then
            if N < F'Last then
               N := N + 1;
               F (N) := To_Unbounded_String (Line (First .. I - 1));
            end if;
            First := I + 1;
         end if;
      end loop;
   end Split_Tabs;

   procedure Check_Pairs (S : Settings_Record; Checks : String; Id : String) is
      First : Positive := Checks'First;
   begin
      if Checks = "" then
         return;
      end if;
      for I in Checks'First .. Checks'Last + 1 loop
         if I > Checks'Last or else Checks (I) = ';' then
            declare
               Pair  : constant String := Checks (First .. I - 1);
               Eq    : constant Natural := Ada.Strings.Fixed.Index (Pair, "=");
               Space : constant Natural := Ada.Strings.Fixed.Index (Pair, " ");
               Key   : constant String := Pair (Pair'First .. Eq - 1);
               V     : constant Long_Float :=
                 Long_Float'Value (Pair (Eq + 1 .. Space - 1));
               Sd    : constant Long_Float :=
                 Long_Float'Value (Pair (Space + 1 .. Pair'Last));
            begin
               Assert (Get (S, Key).Found, Id & ": key " & Key);
               Assert (Near (Value (S, Key), V),
                       Id & ": value of " & Key);
               Assert (Near (Value (S, Key & "_sd"), Sd),
                       Id & ": sd of " & Key);
            end;
            First := I + 1;
         end if;
      end loop;
   end Check_Pairs;

   procedure Replay_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Cases_File);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            F    : Fields;
            N    : Natural;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split_Tabs (Line, F, N);
               declare
                  Id     : constant String := To_String (F (1));
                  Form   : constant String := To_String (F (2));
                  Text   : constant String := Unescape (To_String (F (3)));
                  Expect : constant String := To_String (F (4));
                  Checks : constant String := To_String (F (5));
                  S      : Settings_Record := Default;
                  R      : Config_Result;
               begin
                  Rows := Rows + 1;
                  if Form = "yaml" then
                     Apply_Yaml (S, Text, R);
                  else
                     Apply_Env_Text (S, Text, R);
                  end if;
                  if Expect (Expect'First .. Expect'First + 1) = "ok" then
                     Assert (Succeeded (R), Id & ": expected ok, got "
                             & Error_Kind'Image (R.Error.Kind));
                     Assert (R.Applied = Natural'Value
                               (Expect (Expect'First + 3 .. Expect'Last)),
                             Id & ": applied count");
                  else
                     declare
                        Sp1 : constant Natural :=
                          Ada.Strings.Fixed.Index (Expect, " ");
                        Sp2 : constant Natural :=
                          Ada.Strings.Fixed.Index (Expect, " ", Sp1 + 1);
                     begin
                        Assert (R.Error.Kind = Kind_Of
                                  (Expect (Sp1 + 1 .. Sp2 - 1)),
                                Id & ": kind, got "
                                & Error_Kind'Image (R.Error.Kind));
                        Assert (R.Error.Line = Natural'Value
                                  (Expect (Sp2 + 1 .. Expect'Last)),
                                Id & ": line");
                        Assert (R.Error.Stop > R.Error.Start
                                or else R.Error.Line = 0,
                                Id & ": byte range");
                     end;
                  end if;
                  Check_Pairs (S, Checks, Id);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 40, "all the cases were read");
   end Replay_Cases;

   procedure Defaults_Equal_Data (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      S    : constant Settings_Record := Default;
      File : Ada.Text_IO.File_Type;
      N    : Natural := 0;
   begin
      Assert (Value (S, "cone_half_angle") = Defaults.Cone_Half_Angle_Default,
              "cone");
      Assert (Value (S, "bearing_exponent_ball")
              = Defaults.Bearing_Exponent_Ball_Default, "ball");
      Assert (Value (S, "bearing_exponent_roller")
              = Defaults.Bearing_Exponent_Roller_Default, "roller");
      Assert (Value (S, "size_factor.exponent") = Defaults.Nasa_Rp1123_Exponent,
              "size exponent");
      Assert (Value (S, "endurance_limit.cap")
              = Defaults.Nasa_Rp1123_Endurance_Cap, "cap");
      Assert (Set_Key (S, "constants") = "codata2022", "set key");
      Assert (Is_Valid (S), "defaults are valid");
      --  Each constant of the data file, read in place.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Const_File);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            F    : Fields;
            Cnt  : Natural;
         begin
            Split_Tabs (Line, F, Cnt);
            if To_String (F (1)) = "codata2022" then
               N := N + 1;
               Assert (Near (Value (S, "constants." & To_String (F (2))),
                             Long_Float'Value (To_String (F (3)))),
                       "constant " & To_String (F (2)));
               Assert (Near (Value (S, "constants." & To_String (F (2)) & "_sd"),
                             Long_Float'Value (To_String (F (4)))),
                       "sd " & To_String (F (2)));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (N = 6, "six constants");
      Assert (Info_Count = 6, "six settings described");
      Assert (Info (1).Key.all = "constants", "first info");
      Assert (Ada.Strings.Fixed.Index (Describe (4), "cone_half_angle") = 1,
              "describe");
   end Defaults_Equal_Data;

   procedure Written_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S, Back, Changed : Settings_Record;
      R : Config_Result;
   begin
      S := Default;
      From_Yaml (Yaml (S), Back, R);
      Assert (Succeeded (R) and then Back = S, "default round trip");
      Assert (Ada.Strings.Fixed.Index (Yaml (S), "machdesign:" & LF) = 1,
              "section line");
      Changed := S;
      Set (Changed, "constants.speed_of_light", 3.0e8, 12.5, R);
      Assert (Succeeded (R), "set value");
      Set_Fraction (Changed, "bearing_exponent_ball", 7, 2, R);
      Assert (Succeeded (R), "set fraction");
      Set (Changed, "cone_half_angle", 0.4, 0.01, R);
      Set_Named (Changed, "size_factor", "nasa_rp1123", R);
      Assert (Succeeded (R), "select a set");
      From_Yaml (Yaml (Changed), Back, R);
      Assert (Succeeded (R) and then Back = Changed,
              "changed round trip, bit for bit");
      Assert (Fingerprint (S) = Fingerprint (Default), "same fingerprint");
      Assert (Fingerprint (S) /= Fingerprint (Changed), "other fingerprint");
   end Written_Text;

   procedure Changes_And_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      S, Before : Settings_Record := Default;
      R : Config_Result;
      Used : Boolean;
   begin
      Before := S;
      Set (S, "nope", 1.0, 0.0, R);
      Assert (R.Error.Kind = Unknown_Key and then S = Before, "unknown key");
      Set (S, "constants.speed_of_light", -1.0, 0.0, R);
      Assert (R.Error.Kind = Out_Of_Range and then S = Before, "range");
      Set (S, "constants.speed_of_light_sd", -1.0, 0.0, R);
      Assert (R.Error.Kind = Negative_Std_Dev and then S = Before, "sd");
      Set_Named (S, "constants", "other", R);
      Assert (R.Error.Kind = Unknown_Set, "unknown set");
      Set_Named (S, "constants", "nasa_rp1123", R);
      Assert (R.Error.Kind = Unknown_Set, "set of another field");
      Set_Named (S, "nope", "x", R);
      Assert (R.Error.Kind = Unknown_Key, "unknown set field");
      Set_Fraction (S, "constants.speed_of_light", 1, 0, R);
      Assert (R.Error.Kind = Bad_Number and then S = Before, "1/0");
      Apply_Env_Var (S, "HOME", "/root", Used, R);
      Assert (not Used and then Succeeded (R), "name of another program");
      Apply_Env_Var
        (S, "RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT", " 3e8 ", Used, R);
      Assert (Used and then Succeeded (R)
              and then Value (S, "constants.speed_of_light") = 3.0e8,
              "env var");
      Apply_Env_Var (S, "RICEMATH_MACHDESIGN_NOPE", "1", Used, R);
      Assert (R.Error.Kind = Unknown_Key, "env var unknown key");
      S.Values (1) := Nan;
      Assert (not Is_Valid (S), "a value that is not a number is not valid");
      Set_Default (S);
      Assert (S = Default, "Set_Default");
   end Changes_And_Errors;

   procedure File_Form (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "tests/bin/settings_test.yml";
      File : Ada.Text_IO.File_Type;
      S    : Settings_Record := Default;
      R    : Config_Result;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "machdesign:");
      Ada.Text_IO.Put_Line (File, "  bearing_exponent_ball: 3.5");
      Ada.Text_IO.Close (File);
      Load_File (S, Path, R);
      Assert (Succeeded (R) and then R.Applied = 1
              and then Value (S, "bearing_exponent_ball") = 3.5, "file");
      Load_File (S, "tests/bin/no_such_file.yml", R);
      Assert (R.Error.Kind = Bad_Syntax, "missing file");
      Apply_Environment (S, R);
      Assert (Succeeded (R), "process environment");
   end File_Form;

   procedure With_Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S : Settings_Record := Default;
      R : Config_Result;
      A, B : Result;
   begin
      A := Bolt.Clamped_Member_Stiffness (0.01, 0.017, Layers);
      B := Bolt.Clamped_Member_Stiffness_With (S, 0.01, 0.017, Layers);
      Assert (A.Status = Ok and then B.Value = A.Value, "bolt default");
      Set (S, "cone_half_angle", 0.7, 0.0, R);
      B := Bolt.Clamped_Member_Stiffness_With (S, 0.01, 0.017, Layers);
      Assert (B.Status = Ok and then B.Value /= A.Value, "bolt changed");
      S.Values (15) := 0.1;
      B := Bolt.Clamped_Member_Stiffness_With (S, 0.01, 0.017, Layers);
      Assert (B.Status = Bad_Setting, "bolt bad setting");

      S := Default;
      A := Drive.Bearing_L10_Life (1000.0, 500.0, 3.0);
      B := Drive.Bearing_L10_Life_With (S, Drive.Ball, 1000.0, 500.0);
      Assert (B.Value = A.Value, "life default");
      Set (S, "bearing_exponent_ball", 4.0, 0.0, R);
      B := Drive.Bearing_L10_Life_With (S, Drive.Ball, 1000.0, 500.0);
      Assert (B.Value = 16.0, "life changed");
      B := Drive.Bearing_L10_Hours_With (S, Drive.Ball, 1000.0, 500.0, 10.0);
      A := Drive.Bearing_L10_Hours (1000.0, 500.0, 4.0, 10.0);
      Assert (B.Value = A.Value, "hours changed");
      S.Values (16) := 5.0;
      B := Drive.Bearing_L10_Hours_With (S, Drive.Ball, 1000.0, 500.0, 10.0);
      Assert (B.Status = Bad_Setting, "hours bad setting");

      S := Default;
      A := Fatigue.Endurance_Limit_Estimate (1.0e9);
      B := Fatigue.Endurance_Limit_Estimate_With (S, 1.0e9);
      Assert (B.Value = A.Value, "endurance default");
      Set (S, "endurance_limit.ratio", 0.4, 0.0, R);
      B := Fatigue.Endurance_Limit_Estimate_With (S, 1.0e9);
      Assert (Near (B.Value, 4.0e8), "endurance changed");
      B := Fatigue.Endurance_Limit_Estimate_With (S, -1.0);
      Assert (B.Status = Out_Of_Range or else B.Status = Not_Finite,
              "endurance bad input");
      S.Values (12) := -1.0;
      B := Fatigue.Endurance_Limit_Estimate_With (S, 1.0e9);
      Assert (B.Status = Bad_Setting, "endurance bad setting");
   end With_Forms;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay_Cases'Access, "settings: replay spec/config_cases.tsv");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Defaults_Equal_Data'Access, "settings: defaults equal the data");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Written_Text'Access, "settings: written text gives the same");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Changes_And_Errors'Access, "settings: set, select and errors");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, File_Form'Access, "settings: file and environment");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, With_Forms'Access, "settings: the _with forms read the settings");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Settings");
   end Name;

end Settings_Tests;
