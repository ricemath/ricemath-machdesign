with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Ricemath_Machdesign;     use Ricemath_Machdesign;
with Ricemath_Machdesign.Spring;

package body Spring_Tests is

   use AUnit.Assertions;

   Reference : constant String := "../tests/data/mach_cbs.tsv";

   type Args is array (Positive range <>) of Long_Float;

   function Split (Text : String) return Args is
      Out_Args : Args (1 .. 8);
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

   function Call (Name : String; A : Args) return Result is
   begin
      if Name = "spring_direct_shear_factor" then
         return Spring.Helical_Spring_Direct_Shear_Factor (A (1));
      elsif Name = "spring_stress" then
         return Spring.Helical_Spring_Stress (A (1), A (2), A (3));
      elsif Name = "spring_stress_k" then
         return Spring.Helical_Spring_Stress_K (A (1), A (2), A (3), A (4));
      else
         return Spring.Helical_Spring_Rate (A (1), A (2), A (3), A (4));
      end if;
   end Call;

   --  Replay the rows of the shared reference file for the spring functions.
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
                  Key  : constant String := Line (Line'First .. T1 - 1);
                  Base : constant String := Key (Key'First .. Key'Last - 1);
                  Last : constant Natural := (if T3 = 0 then Line'Last else T3 - 1);
               begin
                  if Base in "spring_direct_shear_factor" | "spring_stress"
                    | "spring_stress_k" | "spring_rate"
                  then
                     declare
                        R    : constant Result :=
                          Call (Base, Split (Line (T1 + 1 .. T2 - 1)));
                        Want : constant Long_Float :=
                          Long_Float'Value (Line (T2 + 1 .. Last));
                     begin
                        Assert (Succeeded (R), Key & " gave an error");
                        Assert (abs (R.Value - Want) <= 1.0e-12 * abs Want,
                                Key & " differs from the reference");
                        Rows := Rows + 1;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 5, "too few spring reference rows were read");
   end Replay;

   type Bits is mod 2 ** 64;
   function To_Float is new Ada.Unchecked_Conversion (Bits, Long_Float);

   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf  : constant Long_Float := To_Float (16#7FF0_0000_0000_0000#);
      Nan  : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);
      R    : Result;
   begin
      R := Spring.Helical_Spring_Direct_Shear_Factor (0.0);
      Assert (R.Status = Out_Of_Range, "factor: c = 0 is out of range");
      Assert (Names.To_String (R.Argument) = "c", "factor: argument name");
      R := Spring.Helical_Spring_Direct_Shear_Factor (Inf);
      Assert (R.Status = Not_Finite, "factor: infinite c");
      R := Spring.Helical_Spring_Stress (100.0, 0.016, 0.0);
      Assert (R.Status = Out_Of_Range, "stress: d = 0");
      R := Spring.Helical_Spring_Stress (Nan, 0.016, 0.002);
      Assert (R.Status = Not_Finite, "stress: NaN force");
      R := Spring.Helical_Spring_Stress_K (100.0, 0.016, 0.002, -1.0);
      Assert (R.Status = Out_Of_Range
              and then Names.To_String (R.Argument) = "k", "stress_k: k < 0");
      R := Spring.Helical_Spring_Rate (80.0e9, 0.002, 0.016, 0.0);
      Assert (R.Status = Out_Of_Range
              and then Names.To_String (R.Argument) = "na", "rate: na = 0");
      Assert (Message (R) = "argument `na` is outside its range",
              "error text");
   end Invalid;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "spring: replay reference rows");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Invalid'Access, "spring: invalid inputs give a status");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Spring");
   end Name;

end Spring_Tests;
