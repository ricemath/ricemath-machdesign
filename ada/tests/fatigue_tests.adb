with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Ricemath_Machdesign;         use Ricemath_Machdesign;
with Ricemath_Machdesign.Checks;
with Ricemath_Machdesign.Fatigue; use Ricemath_Machdesign.Fatigue;

package body Fatigue_Tests is

   use AUnit.Assertions;

   Reference : constant String := "../tests/data/fatigue.tsv";
   Tol       : constant Long_Float := 1.0e-12;
   M         : constant Long_Float := 1.0e6;

   type Bits is mod 2 ** 64;
   function To_Float is new Ada.Unchecked_Conversion (Bits, Long_Float);
   Nan : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);

   function Arg (R : Result) return String is (Names.To_String (R.Argument));
   function Arg (R : Safety_Result) return String is
     (Names.To_String (R.Argument));

   procedure Split (Text : String; A : out Checks.Values; N : out Natural) is
      First : Positive := Text'First;
   begin
      N := 0;
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ',' then
            N := N + 1;
            A (N) := Long_Float'Value (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
   end Split;

   --  The value of a reference key for the given arguments.
   function Call
     (Base : String; A : Checks.Values; Known : out Boolean) return Result
   is
      S : Safety_Result;
      L : Life_Result;
      Mr : Marin_Result;
      function Of_Safety (X : Safety_Result) return Result is
        (if X.Status /= Ok then Make_Error (X.Status, Arg (X))
         else Make_Ok (X.Value));
   begin
      Known := True;
      if Base = "endurance_limit_estimate" then
         return Endurance_Limit_Estimate (A (1));
      elsif Base = "size_factor" then
         return Size_Factor (A (1));
      elsif Base = "surface_factor" then
         return Surface_Factor (A (1), A (2), A (3));
      elsif Base = "marin_endurance_limit" then
         Mr := Marin_Endurance_Limit
           (A (1), (Surface => (True, A (2)), Size => (True, A (3)),
                    Load => (True, A (4)), Temperature => (True, A (5)),
                    Reliability => (True, A (6)),
                    Miscellaneous => (True, A (7))));
         if Mr.Status /= Ok then
            return Make_Error (Mr.Status, Names.To_String (Mr.Argument));
         end if;
         return Make_Ok (Mr.Value);
      elsif Base = "basquin_strength" then
         return Basquin_Strength (A (1), A (2), A (3), A (4));
      elsif Base = "basquin_cycles" then
         L := Basquin_Cycles (A (1), A (2), A (3), A (4));
         if L.Status /= Ok then
            return Make_Error (L.Status, Names.To_String (L.Argument));
         end if;
         return Make_Ok (L.Value);
      elsif Base = "modified_goodman" then
         S := Modified_Goodman (A (1), A (2), A (3), A (4));
      elsif Base = "soderberg" then
         S := Soderberg (A (1), A (2), A (3), A (4));
      elsif Base = "gerber" then
         S := Gerber (A (1), A (2), A (3), A (4));
      elsif Base = "elliptic" then
         S := Elliptic (A (1), A (2), A (3), A (4));
      elsif Base = "langer_first_cycle" then
         S := Langer_First_Cycle (A (1), A (2), A (3));
      else
         Known := False;
         return Make_Ok (0.0);
      end if;
      return Of_Safety (S);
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
                  Cut   : Natural := Key'Last;
                  A     : Checks.Values (1 .. 12);
                  N     : Natural;
                  Known : Boolean;
               begin
                  while Cut > Key'First and then Key (Cut) in '0' .. '9' loop
                     Cut := Cut - 1;
                  end loop;
                  Split (Line (T1 + 1 .. T2 - 1), A, N);
                  declare
                     R : constant Result :=
                       Call (Key (Key'First .. Cut), A (1 .. N), Known);
                     Last : constant Natural :=
                       (if T3 = 0 then Line'Last else T3 - 1);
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
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 31, "too few reference rows were read:" & Natural'Image (Rows));
   end Replay;

   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R  : Result;
      S  : Safety_Result;
      L  : Life_Result;
      Mr : Marin_Result;
      Some_Factor : constant Marin_Factors :=
        (Load => (True, 1.6), others => <>);
   begin
      R := Endurance_Limit_Estimate (0.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "sut", "endurance");
      R := Size_Factor (0.3);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "diameter", "size");
      R := Surface_Factor (6.0e8, 0.0, -0.085);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "a", "surface a");
      Mr := Marin_Endurance_Limit (1.0, Some_Factor);
      Assert (Mr.Status = Out_Of_Range
              and then Names.To_String (Mr.Argument) = "load", "marin load");
      R := Basquin_Strength (999.0, 6.0 * 1.0e8, 2.0e8, 0.9);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "cycles", "strength");
      R := Basquin_Strength (1.0e4, 6.0e8, 2.0e8, Nan);
      Assert (R.Status = Not_Finite and then Arg (R) = "f", "strength f NaN");
      L := Basquin_Cycles (6.0e8, 6.0e8, 2.0e8, 0.9);
      Assert (L.Status = Out_Of_Range
              and then Names.To_String (L.Argument) = "sa", "cycles sa");
      L := Basquin_Cycles (1.5e8, 6.0e8, 2.0e8, 0.9);
      Assert (L.Status = Ok and then L.No_Failure, "no failure expected");
      S := Modified_Goodman (1.0, 1.0, 0.0, 1.0);
      Assert (S.Status = Out_Of_Range and then Arg (S) = "se", "goodman se");
      S := Soderberg (-1.0, 0.0, 1.0, 1.0);
      Assert (S.Status = Out_Of_Range and then Arg (S) = "sa", "soderberg sa");
      S := Gerber (1.0, Nan, 1.0, 1.0);
      Assert (S.Status = Not_Finite and then Arg (S) = "sm", "gerber sm");
      S := Elliptic (1.0, 0.0, 1.0, 0.0);
      Assert (S.Status = Out_Of_Range and then Arg (S) = "strength",
              "elliptic strength");
      S := Langer_First_Cycle (1.0, 0.0, 0.0);
      Assert (S.Status = Out_Of_Range and then Arg (S) = "sy", "langer sy");
      R := Palmgren_Miner_Damage ([1.0, 2.0], [0.0, 5.0]);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "to_failure", "miner");
      R := Palmgren_Miner_Damage ([1.0], [1.0, 2.0]);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "to_failure",
              "miner length");
   end Invalid;

   procedure Known_Values (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Mr : constant Marin_Result := Marin_Endurance_Limit
        (300.0 * M, (Surface => (True, 0.8), Size => (True, 0.9), others => <>));
      S  : Safety_Result;
      R  : Result;
   begin
      Assert (Mr.Status = Ok and then abs (Mr.Value - 216.0 * M) <= Tol * 216.0 * M
              and then Mr.Used = [True, True, False, False, False, False],
              "marin partial");
      S := Modified_Goodman (100.0 * M, -80.0 * M, 200.0 * M, 600.0 * M);
      Assert (abs (S.Value - 2.0) <= Tol, "compression gets no credit");
      S := Langer_First_Cycle (100.0 * M, -80.0 * M, 450.0 * M);
      Assert (abs (S.Value - 2.5) <= Tol, "langer uses |sm|");
      S := Gerber (0.0, -5.0, 1.0, 1.0);
      Assert (S.Status = Ok and then S.No_Load, "no load");
      R := Palmgren_Miner_Damage ([1.0, 2.0], [4.0, 8.0]);
      Assert (R.Status = Ok and then abs (R.Value - 0.5) <= Tol, "miner sum");
      R := Endurance_Limit_Estimate (1.0e9);
      Assert (R.Value = 5.0e8, "endurance ratio");
      R := Endurance_Limit_Estimate (1.4e9 * 1.5);
      Assert (R.Value = 7.0e8, "endurance cap");
   end Known_Values;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "fatigue: replay the reference rows");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Invalid'Access, "fatigue: invalid inputs give a status");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Known_Values'Access, "fatigue: planner numbers and edge cases");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fatigue");
   end Name;

end Fatigue_Tests;
