with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Ricemath_Machdesign;     use Ricemath_Machdesign;
with Ricemath_Machdesign.Bolt;
with Ricemath_Machdesign.Contact;
with Ricemath_Machdesign.Spring;

package body Port_Tests is

   use AUnit.Assertions;

   Reference : constant String := "../tests/data/mach_cbs.tsv";
   Tol       : constant Long_Float := 1.0e-12;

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
            if Text (First .. I - 1) = "inf" then
               Out_Args (N) := To_Float (16#7FF0_0000_0000_0000#);
            else
               Out_Args (N) := Long_Float'Value (Text (First .. I - 1));
            end if;
            First := I + 1;
         end if;
      end loop;
      return Out_Args (1 .. N);
   end Split;

   function Diam (X : Long_Float) return Contact.Diameter is
     (if X > Long_Float'Last then Contact.Flat_Surface
      else Contact.Curved (X));

   function Layers_Of (A : Args) return Bolt.Layer_Array is
      N : constant Natural := (A'Length - 2) / 2;
      L : Bolt.Layer_Array (1 .. N);
   begin
      for I in 1 .. N loop
         L (I) := (Thickness => A (2 + I), E => A (2 + N + I));
      end loop;
      return L;
   end Layers_Of;

   --  The value of a reference key for the given arguments, or an error.
   function Call (Base : String; A : Args; Known : out Boolean) return Result
   is
      use Contact;
      S : Sphere_Result;
      C : Cylinder_Result;
      J : Bolt.Joint_Result;
      function Of_Value (V : Long_Float) return Result is (Make_Ok (V));
   begin
      Known := True;
      if Base = "spring_surge_both" then
         return Spring.Helical_Spring_Surge_Frequency
           (Spring.Both_Held, A (1), A (2), A (3), A (4), A (5));
      elsif Base = "spring_surge_one" then
         return Spring.Helical_Spring_Surge_Frequency
           (Spring.One_Free, A (1), A (2), A (3), A (4), A (5));
      elsif Base = "bolt_stiffness" then
         return Bolt.Bolt_Stiffness (A (1), A (2), A (3), A (4), A (5));
      elsif Base = "bolt_torque" then
         return Bolt.Bolt_Torque (A (1), A (2), A (3));
      elsif Base = "clamped" then
         return Bolt.Clamped_Member_Stiffness (A (1), A (2), Layers_Of (A));
      elsif Base in "bolted_joint_c" | "bolted_joint_sep"
        | "bolted_joint_stress" | "bolted_joint_proof" | "bolted_joint_load"
      then
         J := Bolt.Bolted_Joint (A (1), A (2), A (3), A (4), A (5), A (6), 2);
         if J.Status /= Ok then
            return Make_Error (J.Status, Names.To_String (J.Argument));
         end if;
         return Of_Value
           (if Base = "bolted_joint_c" then J.C
            elsif Base = "bolted_joint_sep" then J.Separation_Factor
            elsif Base = "bolted_joint_stress" then J.Bolt_Stress
            elsif Base = "bolted_joint_proof" then J.Proof_Factor
            else J.Load_Factor);
      elsif Base'Length > 12 and then Base (Base'First .. Base'First + 11)
                                      = "hertz_sphere"
      then
         S := Hertz_Sphere_Contact
           (A (1), A (2), A (3), Diam (A (4)),
            A (5), A (6), Diam (A (7)));
         if S.Status /= Ok then
            return Make_Error (S.Status, Names.To_String (S.Argument));
         end if;
         return Of_Value
           (if Base = "hertz_sphere_a" then S.A
            elsif Base = "hertz_sphere_p" then S.P_Max
            else S.Approach);
      elsif Base'Length > 14 and then Base (Base'First .. Base'First + 13)
                                      = "hertz_cylinder"
      then
         C := Hertz_Cylinder_Contact
           (A (1), A (2), A (3), Diam (A (4)),
            A (5), A (6), Diam (A (7)), A (8));
         if C.Status /= Ok then
            return Make_Error (C.Status, Names.To_String (C.Argument));
         end if;
         return Of_Value (if Base = "hertz_cylinder_b" then C.B else C.P_Max);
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
      Assert (Rows >= 26, "too few reference rows were read:" & Natural'Image (Rows));
   end Replay;

   --  The active coils and the solid length follow from their definitions.
   procedure End_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Spring;
      Nt : constant Long_Float := 12.5;
      D  : constant Long_Float := 0.002;
   begin
      Assert (Helical_Spring_Active_Coils (Plain, Nt).Value = Nt, "plain");
      Assert (Helical_Spring_Active_Coils (Plain_Ground, Nt).Value = Nt - 1.0,
              "plain ground");
      Assert (Helical_Spring_Active_Coils (Squared, Nt).Value = Nt - 2.0,
              "squared");
      Assert (Helical_Spring_Active_Coils (Squared_Ground, Nt).Value
              = Nt - 2.0, "squared ground");
      Assert (abs (Helical_Spring_Solid_Length (Plain, D, Nt).Value
                   - D * (Nt + 1.0)) <= 1.0e-15, "solid plain");
      Assert (abs (Helical_Spring_Solid_Length (Squared_Ground, D, Nt).Value
                   - D * Nt) <= 1.0e-15, "solid squared ground");
   end End_Types;

   function Arg (R : Result) return String is (Names.To_String (R.Argument));

   procedure Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := To_Float (16#7FF8_0000_0000_0000#);
      Lay : constant Bolt.Layer_Array := [(0.01, 2.0e11)];
      R   : Result;
      S   : Contact.Sphere_Result;
      C   : Contact.Cylinder_Result;
      J   : Bolt.Joint_Result;
      use Contact;
   begin
      R := Spring.Helical_Spring_Active_Coils (Spring.Squared, 2.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "nt", "active coils");
      R := Spring.Helical_Spring_Solid_Length (Spring.Plain, 0.0, 5.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "d", "solid d");
      R := Spring.Helical_Spring_Solid_Length (Spring.Plain, 0.002, Nan);
      Assert (R.Status = Not_Finite and then Arg (R) = "nt", "solid nt NaN");
      R := Spring.Helical_Spring_Surge_Frequency
        (Spring.Both_Held, 8.0e10, 0.002, 0.016, 10.0, 0.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "rho", "surge rho");
      S := Hertz_Sphere_Contact
        (0.0, 2.0e11, 0.3, Curved (0.02), 2.0e11, 0.3, Curved (0.02));
      Assert (S.Status = Out_Of_Range
              and then Names.To_String (S.Argument) = "force", "sphere force");
      S := Hertz_Sphere_Contact
        (1000.0, 2.0e11, 0.7, Curved (0.02), 2.0e11, 0.3, Curved (0.02));
      Assert (S.Status = Out_Of_Range
              and then Names.To_String (S.Argument) = "nu1", "sphere nu1");
      C := Hertz_Cylinder_Contact
        (1000.0, 2.0e11, 0.3, Curved (0.02), 2.0e11, 0.3, Curved (0.02), 0.0);
      Assert (C.Status = Out_Of_Range
              and then Names.To_String (C.Argument) = "length", "cyl length");
      R := Bolt.Bolt_Stiffness (1.0e-4, 8.0e-5, 2.0e11, 0.0, 0.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "l_t", "bolt l_t");
      R := Bolt.Clamped_Member_Stiffness (0.02, 0.01, Lay);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "d_w", "clamped d_w");
      R := Bolt.Clamped_Member_Stiffness_With (2.0, 0.01, 0.015, Lay);
      Assert (R.Status = Bad_Setting and then Arg (R) = "cone_half_angle",
              "clamped setting");
      J := Bolt.Bolted_Joint (1.0e9, 3.0e9, 1.0e4, 1.0, 1.0e-4, 6.0e8, 0);
      Assert (J.Status = Out_Of_Range
              and then Names.To_String (J.Argument) = "p", "joint n_bolts");
      R := Bolt.Bolt_Torque (0.2, 0.0, 100.0);
      Assert (R.Status = Out_Of_Range and then Arg (R) = "d", "torque d");
   end Invalid;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "port: replay surge, contact and bolt rows");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, End_Types'Access, "port: end types of the spring");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Invalid'Access, "port: invalid inputs give a status");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Port");
   end Name;

end Port_Tests;
