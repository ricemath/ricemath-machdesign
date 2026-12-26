with Ada.Text_IO;
with Ricemath_Machdesign;          use Ricemath_Machdesign;
with Ricemath_Machdesign.Drive;
with Ricemath_Machdesign.Forms;
with Ricemath_Machdesign.Settings;
with Ricemath_Machdesign.Spring;
with Ricemath_Machdesign.Uncertain; use Ricemath_Machdesign.Uncertain;

procedure Spring_Example is
   R : constant Result := Spring.Helical_Spring_Rate
     (G => 80.0e9, D => 0.002, D_Mean => 0.016, Na => 10.0);
   B : constant Result := Spring.Helical_Spring_Rate
     (G => 80.0e9, D => 0.002, D_Mean => 0.016, Na => 0.0);
   S : Settings.Settings_Record := Settings.Default;
   C : Settings.Config_Result;
   --  Bolt torque with a standard deviation for the coefficient and the diameter.
   U : constant Uncertain_Result := Forms.Bolt_Torque_U
     (K => (Value => 0.2, Std_Dev => 0.02), D => (Value => 0.01, Std_Dev => 0.001),
      Force => Exact (1.0e4));
   --  Safety factor on the Gerber line, with a standard deviation for the stresses.
   G : constant Uncertain_Result := Forms.Gerber_U
     (Sa => (Value => 100.0e6, Std_Dev => 5.0e6), Sm => (Value => 150.0e6, Std_Dev => 5.0e6),
      Se => Exact (200.0e6), Sut => Exact (600.0e6));
begin
   Ada.Text_IO.Put_Line
     ("torque:" & Long_Float'Image (U.Value) & " +/-" & Long_Float'Image (U.Std_Dev));
   Ada.Text_IO.Put_Line
     ("gerber:" & Long_Float'Image (G.Value) & " +/-" & Long_Float'Image (G.Std_Dev));
   if Succeeded (R) then
      Ada.Text_IO.Put_Line ("rate:" & Long_Float'Image (R.Value));
   end if;
   if not Succeeded (B) then
      Ada.Text_IO.Put_Line ("error: " & Message (B));
   end if;

   --  Settings: change the exponent of a ball bearing with a config text.
   Settings.Apply_Yaml
     (S, "machdesign:" & ASCII.LF & "  bearing_exponent_ball: 4" & ASCII.LF, C);
   Ada.Text_IO.Put_Line
     ("life:" & Long_Float'Image
        (Drive.Bearing_L10_Life_With (S, Drive.Ball, 1000.0, 500.0).Value));
   Settings.Apply_Yaml
     (S, "machdesign:" & ASCII.LF & "  bearing_exponent_ball: 9" & ASCII.LF, C);
   Ada.Text_IO.Put_Line
     ("settings error: " & Settings.Message (C.Error.Kind) & " on line"
      & Natural'Image (C.Error.Line));
end Spring_Example;
