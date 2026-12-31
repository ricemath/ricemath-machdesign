with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Machdesign; use Ricemath_Machdesign;
with Ricemath_Machdesign.Batch; use Ricemath_Machdesign.Batch;
with Ricemath_Machdesign.Settings;
with Ricemath_Machdesign.Bolt;
with Ricemath_Machdesign.Drive;
with Ricemath_Machdesign.Fatigue;
with Ricemath_Machdesign.Spring;
with Ricemath_Machdesign.Stress;

package body Batch_Tests is

   type Operation is (Octahedral, Tresca, Spring_Stress, Spring_Rate,
                      Torque, Gear, Endurance);
   type Counts is array (Operation) of Natural;
   type Bits is mod 2 ** 64;
   function To_Float is new Ada.Unchecked_Conversion (Bits, Long_Float);
   Nan : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);

   procedure Call
     (Op : Operation; A, B, C, D, E : Values;
      Output : in out Result_Array; Status : out Result;
      First_Bad : out Natural;
      S : Settings.Settings_Record := Settings.Default)
   is
   begin
      case Op is
         when Octahedral =>
            Octahedral_Shear_Stress_Batch (A, B, C, Output, Status, First_Bad);
         when Tresca =>
            Tresca_Stress_Batch (A, B, C, Output, Status, First_Bad);
         when Spring_Stress =>
            Helical_Spring_Stress_Batch (A, B, C, Output, Status, First_Bad);
         when Spring_Rate =>
            Helical_Spring_Rate_Batch (A, B, C, D, Output, Status, First_Bad);
         when Torque =>
            Bolt_Torque_Batch (A, B, C, Output, Status, First_Bad);
         when Gear =>
            Gear_Tooth_Bending_Stress_Batch (A, B, C, D, E, Output, Status, First_Bad);
         when Endurance =>
            Endurance_Limit_Estimate_Batch (S, A, Output, Status, First_Bad);
      end case;
   end Call;

   function Arity (Op : Operation) return Positive is
     (case Op is
         when Endurance => 1,
         when Spring_Rate => 4,
         when Gear => 5,
         when others => 3);

   function Key (Op : Operation) return String is
     (case Op is
         when Octahedral => "octahedral_shear_stress",
         when Tresca => "tresca_stress",
         when Spring_Stress => "spring_stress",
         when Spring_Rate => "spring_rate",
         when Torque => "bolt_torque",
         when Gear => "gear_bending",
         when Endurance => "endurance_limit_estimate");

   function Scalar
     (Op : Operation; A : Values; S : Settings.Settings_Record) return Result
   is
   begin
      case Op is
         when Octahedral =>
            return Stress.Octahedral_Shear_Stress (A (1), A (2), A (3));
         when Tresca =>
            return Stress.Tresca_Stress (A (1), A (2), A (3));
         when Spring_Stress =>
            return Spring.Helical_Spring_Stress (A (1), A (2), A (3));
         when Spring_Rate =>
            return Spring.Helical_Spring_Rate (A (1), A (2), A (3), A (4));
         when Torque =>
            return Bolt.Bolt_Torque (A (1), A (2), A (3));
         when Gear =>
            return Drive.Gear_Tooth_Bending_Stress (A (1), A (2), A (3), A (4), A (5));
         when Endurance =>
            return Fatigue.Endurance_Limit_Estimate_With (S, A (1));
      end case;
   end Scalar;

   procedure Check_Row (Op : Operation; Text : String; Want : Long_Float) is
      Args : Values (1 .. 5) := [others => 0.0];
      N : Natural := 0;
      Start : Positive := Text'First;
      Output : Result_Array (8 .. 10);
      Status, Good : Result;
      First_Bad : Natural;
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ',' then
            N := N + 1;
            Args (N) := Long_Float'Value (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Assert (N = Arity (Op), "oracle arity");
      --  Given oracle inputs with different array bounds, when batched,
      --  then each result agrees with the independent reference value.
      Call (Op, [2 .. 4 => Args (1)], [5 .. 7 => Args (2)],
            [11 .. 13 => Args (3)], [1 .. 3 => Args (4)],
            [20 .. 22 => Args (5)], Output, Status, First_Bad);
      Assert (Status.Status = Ok and then First_Bad = 0, Key (Op) & " status");
      for R of Output loop
         Assert (R.Status = Ok and then
                   abs (R.Value - Want) <= 128.0 * Long_Float'Model_Epsilon
                     * Long_Float'Max (1.0, abs Want), Key (Op) & " oracle");
      end loop;
      Good := Output (9);
      declare
         Before : constant Result_Array := Output;
         Empty : constant Values (1 .. 0) := [others => 0.0];
         V : constant Values (2 .. 4) := [others => Args (1)];
         Short : Result_Array (1 .. 0);
      begin
         --  Every length check must finish before it writes any result.
         for Bad in 1 .. Arity (Op) loop
            Call (Op, (if Bad = 1 then Empty else V),
                  (if Bad = 2 then Empty else V),
                  (if Bad = 3 then Empty else V),
                  (if Bad = 4 then Empty else V),
                  (if Bad = 5 then Empty else V), Output, Status, First_Bad);
            Assert (Status.Status = Out_Of_Range and then First_Bad = 0
                      and then Output = Before, Key (Op) & " length atomicity");
         end loop;
         Call (Op, Empty, Empty, Empty, Empty, Empty, Short, Status, First_Bad);
         Assert (Status.Status = Ok and then First_Bad = 0, "empty batch");
      end;
      --  Bad elements keep the scalar error and do not stop later elements.
      Call (Op, [2 => Nan, 3 => Args (1), 4 => Nan],
            [5 .. 7 => Args (2)], [11 .. 13 => Args (3)],
            [1 .. 3 => Args (4)], [20 .. 22 => Args (5)],
            Output, Status, First_Bad);
      Assert (Status.Status = Not_Finite and then First_Bad = 8,
              Key (Op) & " first invalid element");
      Assert (Output (8) = Status and then Output (10) = Status
                and then Output (9) = Good,
              Key (Op) & " continue after error");
      --  Distinct middle-lane inputs must produce the scalar result exactly.
      declare
         Half : Values := Args;
         S : Settings.Settings_Record := Settings.Default;
         Config : Settings.Config_Result;
         procedure Mixed is
         begin
            Call (Op, [Args (1), Half (1), Args (1)],
                  [Args (2), Half (2), Args (2)], [Args (3), Half (3), Args (3)],
                  [Args (4), Half (4), Args (4)], [Args (5), Half (5), Args (5)],
                  Output, Status, First_Bad, S);
            Assert (Output (8) = Scalar (Op, Args, S)
                      and then Output (9) = Scalar (Op, Half, S)
                      and then Output (10) = Output (8), Key (Op) & " scalar equality");
         end Mixed;
      begin
         for V of Half loop
            V := V / 2.0;
         end loop;
         Mixed;
         --  Exercise the non-finite check for every input, in the middle.
         for Bad in 1 .. Arity (Op) loop
            declare
               Saved : constant Long_Float := Half (Bad);
            begin
               Half (Bad) := Nan;
               Mixed;
               Assert (Status.Status = Not_Finite and then First_Bad = 9,
                       Key (Op) & " invalid middle lane");
               Half (Bad) := Saved;
            end;
         end loop;
         if Op = Endurance then
            Settings.Set (S, "endurance_limit.sut_limit", Args (1) / 4.0,
                          Result => Config);
            Assert (Settings.Succeeded (Config), "custom boundary");
            Settings.Set (S, "endurance_limit.cap", Want / 2.0, Result => Config);
            Assert (Settings.Succeeded (Config), "custom cap");
            Mixed;
            Assert (Output (8).Value = Want / 2.0, "batch uses custom settings");
            S.Values (S.Values'First) := Nan;
            Mixed;
            Assert (Status.Status = Bad_Setting and then First_Bad = 8,
                    "invalid settings reach every element");
         end if;
      end;
   end Check_Row;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Counts := [others => 0];
   begin
      for Op in Operation loop
         declare
            Path : constant String := "../tests/data/" &
              (case Op is
                  when Octahedral | Tresca => "stress.tsv",
                  when Spring_Stress | Spring_Rate | Torque => "mach_cbs.tsv",
                  when Gear => "mach_drive.tsv",
                  when Endurance => "fatigue.tsv");
         begin
            Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
            while not Ada.Text_IO.End_Of_File (File) loop
               declare
                  Line : constant String := Ada.Text_IO.Get_Line (File);
                  T1 : constant Natural := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT);
                  T2 : constant Natural := Ada.Strings.Fixed.Index
                    (Line, "" & ASCII.HT, T1 + 1);
                  T3 : constant Natural := Ada.Strings.Fixed.Index
                    (Line, "" & ASCII.HT, T2 + 1);
               begin
                  if T1 > 1 and then Line (Line'First .. T1 - 2) = Key (Op) then
                     Check_Row (Op, Line (T1 + 1 .. T2 - 1),
                                Long_Float'Value (Line (T2 + 1 .. T3 - 1)));
                     Seen (Op) := Seen (Op) + 1;
                  end if;
               end;
            end loop;
            Ada.Text_IO.Close (File);
         end;
         Assert (Seen (Op) > 0, Key (Op) & " has no replay rows");
      end loop;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Replay;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "batch: oracle replay, bounds, empty, lengths and errors");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Batch");
   end Name;

end Batch_Tests;
