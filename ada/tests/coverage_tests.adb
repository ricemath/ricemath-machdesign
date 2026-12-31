with Ada.Characters.Handling;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;

--  Every function of the C header (plain, _u and _propagate) must be in the Ada library, unless
--  its module is on the list of open modules. A complete module must not be
--  on the list. The test runs from the folder ada/.
package body Coverage_Tests is

   use AUnit.Assertions;

   Header   : constant String := "../capi/include/ricemath_machdesign.h";
   Rust_Dir : constant String := "../src";
   Ada_Dir  : constant String := "src";
   Prefix   : constant String := "int32_t rm_machdesign_";

   --  The modules of src/ that the Ada library does not finish yet, each
   --  between spaces. Remove a module here when its functions are all in Ada.
   Open_Modules : constant String := " ";

   --  The same for the names that end in _u and _propagate (the forms with a
   --  standard deviation). The modules spring, bolt, stress, fatigue and fracture are complete.
   --  Batch names are checked along with the plain functions.
   Open_Form_Modules : constant String := " ";

   function Ends_With (S, Suffix : String) return Boolean is
     (S'Length >= Suffix'Length
      and then S (S'Last - Suffix'Length + 1 .. S'Last) = Suffix);

   function Starts_With (S, P : String) return Boolean is
     (S'Length >= P'Length and then S (S'First .. S'First + P'Length - 1) = P);

   function Read_File (Path : String) return String is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Text);
   end Read_File;

   --  True when Text has Pattern followed by a space, a line end or "(" or "<".
   function Has_Word (Text, Pattern : String) return Boolean is
      From : Positive := Text'First;
   begin
      loop
         declare
            At_Index : constant Natural :=
              Ada.Strings.Fixed.Index (Text, Pattern, From);
            After    : constant Natural := At_Index + Pattern'Length;
         begin
            if At_Index = 0 then
               return False;
            end if;
            if After > Text'Last
              or else Text (After) in ' ' | ASCII.LF | '(' | '<' | ';'
            then
               return True;
            end if;
            From := At_Index + 1;
         end;
      end loop;
   end Has_Word;

   --  All the text of the files that match Pattern in Dir, one string each.
   type Source is record
      Module : Unbounded_String;
      Text   : Unbounded_String;
   end record;
   type Sources is array (1 .. 64) of Source;

   procedure Load
     (Dir, Pattern : String; List : out Sources; Count : out Natural)
   is
      use Ada.Directories;
      Search : Search_Type;
      Item   : Directory_Entry_Type;
   begin
      Count := 0;
      Start_Search (Search, Dir, Pattern);
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Item);
         Count := Count + 1;
         List (Count).Module := To_Unbounded_String (Base_Name (Simple_Name (Item)));
         List (Count).Text := To_Unbounded_String
           (Ada.Characters.Handling.To_Lower (Read_File (Full_Name (Item))));
      end loop;
      End_Search (Search);
   end Load;

   --  Each module of the list has a function in the header and a missing one.
   procedure Check_Open (List : String; Seen, Incomplete : Unbounded_String) is
      pragma Warnings (Off, "loop range is null");
      First : Positive := List'First + 1;
   begin
      for I in List'First + 1 .. List'Last loop
         if List (I) = ' ' then
            declare
               M : constant String := List (First .. I - 1);
            begin
               Assert (Ada.Strings.Fixed.Index
                         (To_String (Seen), " " & M & " ") > 0,
                       "module " & M & " on the open list has no function");
               Assert (Ada.Strings.Fixed.Index
                         (To_String (Incomplete), M & " ") > 0,
                       "module " & M & " is complete: remove it from the"
                       & " open list");
            end;
            First := I + 1;
         end if;
      end loop;
      pragma Warnings (On, "loop range is null");
   end Check_Open;

   procedure Cover (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust, Ada_Src : Sources;
      N_Rust, N_Ada : Natural;
      File          : Ada.Text_IO.File_Type;
      Total, Have   : Natural := 0;
      Missing       : Unbounded_String;
      --  Modules that have at least one missing function.
      Incomplete    : Unbounded_String := To_Unbounded_String (" ");
      Seen          : Unbounded_String := To_Unbounded_String (" ");
      Incomplete_F  : Unbounded_String := To_Unbounded_String (" ");
      Seen_F        : Unbounded_String := To_Unbounded_String (" ");
   begin
      Load (Rust_Dir, "*.rs", Rust, N_Rust);
      Load (Ada_Dir, "*.ads", Ada_Src, N_Ada);
      Assert (N_Rust > 0 and then N_Ada > 0, "source folders not found");
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Header);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Starts_With (L, Prefix) then
               declare
                  Paren : constant Natural := Ada.Strings.Fixed.Index (L, "(");
                  Name  : constant String :=
                    L (L'First + Prefix'Length .. Paren - 1);
                  Module : Unbounded_String;
                  Found  : Boolean := False;
                  Is_Form : constant Boolean :=
                    Ends_With (Name, "_u") or else Ends_With (Name, "_propagate");
                  Open   : constant String :=
                    (if Is_Form then Open_Form_Modules else Open_Modules);
               begin
                  if Name /= "settings_size" and then Name /= "settings_align"
                  then
                     Total := Total + 1;
                     --  The C names settings_<op> are the operations of
                     --  Ricemath_Machdesign.Settings (a function or a
                     --  procedure <op>). The block size and alignment of
                     --  the C library have no Ada counterpart: Ada has a
                     --  record.
                     if Starts_With (Name, "settings_") then
                        Module := To_Unbounded_String ("settings");
                     else
                        for I in 1 .. N_Rust loop
                           --  A form can come from a macro: its name is then
                           --  a line of the macro call, in the file of the
                           --  function.
                           if Has_Word (To_String (Rust (I).Text),
                                        "pub fn " & Name)
                             or else (Is_Form
                                      and then Ada.Strings.Fixed.Index
                                        (To_String (Rust (I).Text),
                                         ASCII.LF & "    " & Name & "," & ASCII.LF)
                                        > 0)
                           then
                              Module := Rust (I).Module;
                              exit;
                           end if;
                        end loop;
                     end if;
                     Assert (Module /= Null_Unbounded_String,
                             Name & " has no module in src/");
                     for I in 1 .. N_Ada loop
                        if Has_Word (To_String (Ada_Src (I).Text),
                                     "function " & Name)
                          or else Has_Word (To_String (Ada_Src (I).Text),
                                            "procedure " & Name)
                          or else
                            (Starts_With (Name, "settings_")
                             and then
                               (Has_Word (To_String (Ada_Src (I).Text),
                                          "function " & Name (Name'First + 9 .. Name'Last))
                                or else Has_Word
                                  (To_String (Ada_Src (I).Text),
                                   "procedure "
                                   & Name (Name'First + 9 .. Name'Last))))
                        then
                           Found := True;
                        end if;
                     end loop;
                     if Found then
                        Have := Have + 1;
                     else
                        if Ada.Strings.Fixed.Index
                             (Open, " " & To_String (Module) & " ") = 0
                        then
                           Append (Missing, " " & Name);
                        end if;
                        if Is_Form then
                           Append (Incomplete_F, To_String (Module) & " ");
                        else
                           Append (Incomplete, To_String (Module) & " ");
                        end if;
                     end if;
                     if Is_Form then
                        Append (Seen_F, To_String (Module) & " ");
                     else
                        Append (Seen, To_String (Module) & " ");
                     end if;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Total > 0, "no function name found in the C header");
      Assert (Length (Missing) = 0,
              "functions missing from the Ada library:" & To_String (Missing));

      --  A module on an open list must still have a missing function.
      Check_Open (Open_Modules, Seen, Incomplete);
      Check_Open (Open_Form_Modules, Seen_F, Incomplete_F);
      Ada.Text_IO.Put_Line
        ("coverage:" & Natural'Image (Have) & " of"
         & Natural'Image (Total) & " functions ported");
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
