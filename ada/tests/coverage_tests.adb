with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;

package body Coverage_Tests is

   use AUnit.Assertions;

   Header : constant String := "../capi/include/ricemath_machdesign.h";
   Prefix : constant String := "int32_t rm_machdesign_";

   --  Plain functions that the Ada library has. One line for each.
   Ported : constant array (Positive range <>) of access constant String :=
     (new String'("helical_spring_direct_shear_factor"),
      new String'("helical_spring_stress"),
      new String'("helical_spring_stress_k"),
      new String'("helical_spring_rate"));

   function Ends_With (S, Suffix : String) return Boolean is
     (S'Length >= Suffix'Length
      and then S (S'Last - Suffix'Length + 1 .. S'Last) = Suffix);

   --  Reads the C header: every plain function name, one per line of the
   --  result (separated by a space).
   procedure Read_Header (Names : out Unbounded_String; Count : out Natural) is
      File : Ada.Text_IO.File_Type;
   begin
      Names := To_Unbounded_String (" ");
      Count := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Header);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if L'Length > Prefix'Length
              and then L (L'First .. L'First + Prefix'Length - 1) = Prefix
            then
               declare
                  Paren : constant Natural := Ada.Strings.Fixed.Index (L, "(");
                  Name  : constant String :=
                    L (L'First + Prefix'Length .. Paren - 1);
               begin
                  if not (Ends_With (Name, "_u")
                          or else Ends_With (Name, "_propagate")
                          or else Ends_With (Name, "_batch"))
                  then
                     Append (Names, Name & " ");
                     Count := Count + 1;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Read_Header;

   procedure Cover (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Names : Unbounded_String;
      Count : Natural;
   begin
      Read_Header (Names, Count);
      Assert (Count > 0, "no function name found in the C header");
      for P of Ported loop
         Assert (Ada.Strings.Fixed.Index (To_String (Names), " " & P.all & " ") > 0,
                 P.all & " is not in the C header");
      end loop;
      Ada.Text_IO.Put_Line
        ("coverage:" & Natural'Image (Ported'Length) & " of"
         & Natural'Image (Count) & " plain functions ported");
   end Cover;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Cover'Access, "coverage: header names");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Coverage");
   end Name;

end Coverage_Tests;
