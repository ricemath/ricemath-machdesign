with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Machdesign;        use Ricemath_Machdesign;
with Ricemath_Machdesign.Stress; use Ricemath_Machdesign.Stress;

package body Stress_Tests is

   use AUnit.Assertions;

   Reference : constant String := "../tests/data/stress.tsv";
   Tol       : constant Long_Float := 1.0e-12;  --  as the Rust replay tests

   type Args is array (Positive range <>) of Long_Float;

   function Split (Text : String) return Args is
      Out_Args : Args (1 .. 8);
      N        : Natural := 0;
      First    : Positive := Text'First;
   begin
      if Text = "-" then
         return Out_Args (1 .. 0);
      end if;
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ',' then
            N := N + 1;
            Out_Args (N) := Long_Float'Value (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Out_Args (1 .. N);
   end Split;

   function Tensor_Of (A : Args) return Tensor is
     (XX => A (1), YY => A (2), ZZ => A (3),
      XY => A (4), YZ => A (5), ZX => A (6));

   function Close (A, B : Long_Float) return Boolean is
     (abs (A - B) <= Tol * Long_Float'Max (abs B, 1.0e-300));

   function Arg (S : Names.Bounded_String) return String is
     (Names.To_String (S));

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            T1   : constant Natural :=
              Ada.Strings.Fixed.Index (Line, "" & ASCII.HT);
            T2   : constant Natural :=
              (if T1 = 0 then 0
               else Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T1 + 1));
            T3   : constant Natural :=
              (if T2 = 0 then 0
               else Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T2 + 1));
         begin
            if T3 /= 0 then
               declare
                  Key  : constant String := Line (Line'First .. T1 - 1);
                  Base : constant String :=
                    Ada.Strings.Fixed.Trim
                      (Key, Ada.Strings.Maps.To_Set ("0123456789"),
                       Ada.Strings.Maps.Null_Set);
                  X    : constant Args := Split (Line (T1 + 1 .. T2 - 1));
                  Y    : constant Args := Split (Line (T2 + 1 .. T3 - 1));
                  Ok_Row : Boolean := True;

                  procedure Safety (S : Safety_Result) is
                  begin
                     Ok_Row := S.Status = Ok and then not S.No_Load
                       and then Close (S.Factor, Y (1));
                  end Safety;
               begin
                  if Base = "stress_transform_2d" then
                     declare
                        R : constant Transform_Result :=
                          Stress_Transform_2d (X (1), X (2), X (3), X (4));
                     begin
                        Ok_Row := R.Status = Ok and then Close (R.Sigma_X, Y (1))
                          and then Close (R.Sigma_Y, Y (2))
                          and then Close (R.Tau, Y (3));
                     end;
                  elsif Base = "mohr_circle_2d" then
                     declare
                        R : constant Mohr_Result :=
                          Mohr_Circle_2d (X (1), X (2), X (3));
                     begin
                        Ok_Row := R.Status = Ok and then Close (R.Centre, Y (1))
                          and then Close (R.Radius, Y (2))
                          and then Close (R.Sigma_1, Y (3))
                          and then Close (R.Sigma_2, Y (4))
                          and then Close (R.Tau_Max, Y (5))
                          and then Close (R.Theta_P, Y (6));
                     end;
                  elsif Base = "stress_invariants_3d" then
                     declare
                        R : constant Invariants_Result :=
                          Stress_Invariants_3d (Tensor_Of (X));
                     begin
                        Ok_Row := R.Status = Ok and then Close (R.I1, Y (1))
                          and then Close (R.I2, Y (2))
                          and then Close (R.I3, Y (3));
                     end;
                  elsif Base = "principal_stresses_3d" then
                     declare
                        R : constant Principal_Result :=
                          Principal_Stresses_3d (Tensor_Of (X));
                     begin
                        Ok_Row := R.Status = Ok and then Close (R.S1, Y (1))
                          and then Close (R.S2, Y (2))
                          and then Close (R.S3, Y (3));
                     end;
                  elsif Base = "octahedral_shear_stress" then
                     declare
                        R : constant Result :=
                          Octahedral_Shear_Stress (X (1), X (2), X (3));
                     begin
                        Ok_Row := Succeeded (R) and then Close (R.Value, Y (1));
                     end;
                  elsif Base = "von_mises_stress" then
                     declare
                        R : constant Result := Von_Mises_Stress (Tensor_Of (X));
                     begin
                        Ok_Row := Succeeded (R) and then Close (R.Value, Y (1));
                     end;
                  elsif Base = "tresca_stress" then
                     declare
                        R : constant Result :=
                          Tresca_Stress (X (1), X (2), X (3));
                        Q : constant Result :=
                          Tresca_Stress (X (3), X (1), X (2));
                     begin
                        Ok_Row := Succeeded (R) and then Close (R.Value, Y (1))
                          and then Close (Q.Value, Y (1));
                     end;
                  elsif Base = "von_mises_safety_factor" then
                     Safety (Von_Mises_Safety_Factor (Tensor_Of (X), X (7)));
                  elsif Base = "tresca_safety_factor" then
                     Safety (Tresca_Safety_Factor (X (1), X (2), X (3), X (4)));
                  elsif Base = "max_normal_stress_safety_factor" then
                     Safety (Max_Normal_Stress_Safety_Factor
                               (X (1), X (2), X (3), X (4)));
                  elsif Base = "coulomb_mohr_safety_factor" then
                     Safety (Coulomb_Mohr_Safety_Factor
                               (X (1), X (2), X (3), X (4)));
                  elsif Base = "modified_mohr_safety_factor" then
                     Safety (Modified_Mohr_Safety_Factor
                               (X (1), X (2), X (3), X (4)));
                  else
                     Assert (False, "unknown reference key " & Key);
                  end if;
                  Assert (Ok_Row, Key & " differs from the reference");
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 35, "too few reference rows:" & Natural'Image (Rows));
   end Replay;

   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := 0.0 / 0.0 * 0.0;
      Zero : constant Long_Float := 0.0;
      Bad : constant Tensor := (XX => Long_Float'Last * 2.0 * (1.0 + Zero),
                                others => 0.0);
      Tn  : constant Tensor := (XX => 1.0, others => 0.0);
      R   : Result;
      S   : Safety_Result;
      pragma Unreferenced (Nan);
   begin
      declare
         A : constant Transform_Result :=
           Stress_Transform_2d (1.0, 2.0, 3.0, Long_Float'Last * 2.0 * (1.0 + Zero));
      begin
         Assert (A.Status = Not_Finite and then Arg (A.Argument) = "theta",
                 "transform theta");
      end;
      declare
         A : constant Mohr_Result :=
           Mohr_Circle_2d (1.0, Long_Float'Last * 2.0 * (1.0 + Zero), 3.0);
      begin
         Assert (A.Status = Not_Finite and then Arg (A.Argument) = "sigma_y",
                 "mohr sigma_y");
      end;
      declare
         A : constant Invariants_Result := Stress_Invariants_3d (Bad);
         B : constant Principal_Result := Principal_Stresses_3d (Bad);
      begin
         Assert (A.Status = Not_Finite and then Arg (A.Argument) = "xx",
                 "invariants xx");
         Assert (B.Status = Not_Finite and then Arg (B.Argument) = "xx",
                 "principal xx");
      end;
      R := Octahedral_Shear_Stress (1.0, Long_Float'Last * 2.0 * (1.0 + Zero), 0.0);
      Assert (R.Status = Not_Finite and then Arg (R.Argument) = "sigma_2",
              "octahedral");
      R := Von_Mises_Stress (Bad);
      Assert (R.Status = Not_Finite and then Arg (R.Argument) = "xx",
              "von mises");
      R := Tresca_Stress (1.0, 2.0, Long_Float'Last * 2.0 * (1.0 + Zero));
      Assert (R.Status = Not_Finite and then Arg (R.Argument) = "sigma_3",
              "tresca");
      S := Von_Mises_Safety_Factor (Tn, 0.0);
      Assert (S.Status = Out_Of_Range and then Arg (S.Argument) = "sy",
              "von mises sf");
      S := Tresca_Safety_Factor (1.0, 2.0, 3.0, -1.0);
      Assert (S.Status = Out_Of_Range and then Arg (S.Argument) = "sy",
              "tresca sf");
      S := Max_Normal_Stress_Safety_Factor (1.0, 2.0, 3.0, 4.0);
      Assert (S.Status = Out_Of_Range and then Arg (S.Argument) = "s1",
              "max normal s1 < s3");
      S := Coulomb_Mohr_Safety_Factor (2.0, 1.0, 0.0, 4.0);
      Assert (S.Status = Out_Of_Range and then Arg (S.Argument) = "sut",
              "coulomb sut");
      S := Modified_Mohr_Safety_Factor (2.0, 1.0, 5.0, 4.0);
      Assert (S.Status = Out_Of_Range and then Arg (S.Argument) = "suc",
              "modified suc < sut");
   end Invalid;

   procedure Edge (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Zero : constant Tensor := (others => 0.0);
   begin
      Assert (Von_Mises_Safety_Factor (Zero, 250.0e6).No_Load, "zero tensor");
      Assert (Tresca_Safety_Factor (5.0, 5.0, 5.0, 250.0e6).No_Load,
              "equal stresses");
      Assert (Mohr_Circle_2d (5.0, 5.0, 0.0).Theta_P = 0.0, "theta at R=0");
      Assert (Principal_Stresses_3d ((XX => 1.0, YY => 3.0, ZZ => 2.0,
                                      others => 0.0)).S1 = 3.0, "order");
   end Edge;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "stress: replay of tests/data/stress.tsv");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Invalid'Access, "stress: invalid inputs give a status");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Edge'Access, "stress: no load and equal roots");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Stress");
   end Name;

end Stress_Tests;
