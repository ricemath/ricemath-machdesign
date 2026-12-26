with Ada.Text_IO;
with Ricemath_Machdesign;        use Ricemath_Machdesign;
with Ricemath_Machdesign.Spring;

procedure Spring_Example is
   R : constant Result := Spring.Helical_Spring_Rate
     (G => 80.0e9, D => 0.002, D_Mean => 0.016, Na => 10.0);
   B : constant Result := Spring.Helical_Spring_Rate
     (G => 80.0e9, D => 0.002, D_Mean => 0.016, Na => 0.0);
begin
   if Succeeded (R) then
      Ada.Text_IO.Put_Line ("rate:" & Long_Float'Image (R.Value));
   end if;
   if not Succeeded (B) then
      Ada.Text_IO.Put_Line ("error: " & Message (B));
   end if;
end Spring_Example;
