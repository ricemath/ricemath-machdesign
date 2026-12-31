with Ada.Characters.Handling;
with Ada.Characters.Latin_1;
with Ada.Environment_Variables;
with Ada.IO_Exceptions;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Ricemath_Machdesign.Settings is

   use type Data.Field_Id;

   Section : constant String := "machdesign";
   Prefix  : constant String := "RICEMATH_MACHDESIGN_";
   LF      : constant Character := Ada.Characters.Latin_1.LF;
   CR      : constant Character := Ada.Characters.Latin_1.CR;
   HT      : constant Character := Ada.Characters.Latin_1.HT;

   Limit : constant := 2 ** 53;  --  spec/exact.md: size of a numerator

   Fail : exception;
   --  Internal. Context.Err is set before it is raised; the public
   --  procedures catch it.

   type Place is record
      Line  : Natural := 0;
      Start : Natural := 0;
      Stop  : Natural := 0;
   end record;

   type Flag_Array is array (1 .. Data.Slot_Count) of Boolean;
   type Set_Flags is array (Data.Set_Field) of Boolean;

   type Context is record
      Phase      : Natural := 0;
      Check_Dup  : Boolean := False;
      CI         : Boolean := False;
      Seen_Value : Flag_Array := [others => False];
      Seen_Sd    : Flag_Array := [others => False];
      Seen_Set   : Set_Flags := [others => False];
      Err        : Config_Error;
   end record;

   procedure Raise_At (C : in out Context; Kind : Error_Kind; P : Place);
   pragma No_Return (Raise_At);

   procedure Raise_At (C : in out Context; Kind : Error_Kind; P : Place) is
   begin
      C.Err := (Kind => Kind, Line => P.Line, Start => P.Start,
                Stop => P.Stop);
      raise Fail;
   end Raise_At;

   function Lower (S : String) return String
     renames Ada.Characters.Handling.To_Lower;

   function Same (A, B : String; CI : Boolean) return Boolean is
     (if CI then Lower (A) = Lower (B) else A = B);

   function Field_Name (F : Data.Field_Id) return String is
     (if F = Data.None then "" else Lower (Data.Field_Id'Image (F)));

   function Message (Kind : Error_Kind) return String is
   begin
      case Kind is
         when No_Error          => return "";
         when Unknown_Key       => return "unknown key";
         when Unknown_Set       => return "unknown set name";
         when Bad_Number        => return "value is not a finite number";
         when Out_Of_Range      => return "value is outside its range";
         when Negative_Std_Dev  => return "standard deviation is negative";
         when Bad_Syntax        => return "text is not in the accepted form";
         when Too_Deep          => return "block is deeper than two levels";
         when Duplicate_Key     => return "key occurs two times";
         when Duplicate_Section => return "section occurs two times";
         when Not_Supported     => return "YAML form is not supported";
      end case;
   end Message;

   ---------------------------------------------------------------
   --  Defaults and access by key
   ---------------------------------------------------------------

   procedure Set_Default (S : out Settings_Record) is
   begin
      S := (Values => [others => 0.0], Sds => [others => 0.0],
            Set_Keys => Data.Default_Keys);
      for R of Data.Rows loop
         if R.Field = Data.None
           or else R.Set_Key.all = Names.To_String (Data.Default_Keys (R.Field))
         then
            S.Values (R.Slot) := R.Value;
            S.Sds (R.Slot) := R.Sd;
         end if;
      end loop;
   end Set_Default;

   function Default return Settings_Record is
      S : Settings_Record;
   begin
      Set_Default (S);
      return S;
   end Default;

   function Find_Set (Name : String; CI : Boolean) return Data.Field_Id is
   begin
      for F in Data.Set_Field loop
         if Same (Field_Name (F), Name, CI) then
            return F;
         end if;
      end loop;
      return Data.None;
   end Find_Set;

   function Find_Slot
     (Field, Name : String; CI : Boolean) return Natural is
   begin
      for I in Data.Slots'Range loop
         if Same (Field_Name (Data.Slots (I).Field), Field, CI)
           and then Same (Data.Slots (I).Name.all, Name, CI)
         then
            return I;
         end if;
      end loop;
      return 0;
   end Find_Slot;

   function Ends_With_Sd (Name : String; CI : Boolean) return Boolean is
     (Name'Length > 3
      and then Same (Name (Name'Last - 2 .. Name'Last), "_sd", CI));

   type Target_Kind is (No_Target, Select_Set, Value_Slot, Sd_Slot);
   type Target is record
      Kind  : Target_Kind := No_Target;
      Field : Data.Field_Id := Data.None;
      Slot  : Natural := 0;
   end record;

   function Find_Target (Field, Name : String; CI : Boolean) return Target is
      F : Data.Field_Id := Data.None;
      I : Natural;
   begin
      if Field = "" then
         F := Find_Set (Name, CI);
      elsif Same (Name, "set", CI) then
         F := Find_Set (Field, CI);
      end if;
      if F /= Data.None then
         return (Select_Set, F, 0);
      end if;
      I := Find_Slot (Field, Name, CI);
      if I > 0 then
         return (Value_Slot, Data.None, I);
      end if;
      if Ends_With_Sd (Name, CI) then
         I := Find_Slot (Field, Name (Name'First .. Name'Last - 3), CI);
         if I > 0 then
            return (Sd_Slot, Data.None, I);
         end if;
      end if;
      return (others => <>);
   end Find_Target;

   --  Split a key at its first dot (Rust: split_key).
   procedure Split_Key (Key : String; Field, Name : out Unbounded_String) is
      Dot : constant Natural := Ada.Strings.Fixed.Index (Key, ".");
   begin
      if Dot = 0 then
         Field := Null_Unbounded_String;
         Name := To_Unbounded_String (Key);
      else
         Field := To_Unbounded_String (Key (Key'First .. Dot - 1));
         Name := To_Unbounded_String (Key (Dot + 1 .. Key'Last));
      end if;
   end Split_Key;

   function Resolve (Key : String) return Target is
      F, N : Unbounded_String;
   begin
      Split_Key (Key, F, N);
      declare
         T : constant Target :=
           Find_Target (To_String (F), To_String (N), False);
      begin
         --  A set name and "set" are not numbers.
         if T.Kind in Value_Slot | Sd_Slot then
            return T;
         end if;
         return (others => <>);
      end;
   end Resolve;

   function Get (S : Settings_Record; Key : String) return Measured is
      T : constant Target := Resolve (Key);
   begin
      case T.Kind is
         when Value_Slot => return (True, S.Values (T.Slot));
         when Sd_Slot    => return (True, S.Sds (T.Slot));
         when others     => return (False, 0.0);
      end case;
   end Get;

   function Value (S : Settings_Record; Key : String) return Long_Float is
     (Get (S, Key).Value);

   function Set_Key (S : Settings_Record; Field : String) return String is
      F : constant Data.Field_Id := Find_Set (Field, False);
   begin
      if F = Data.None then
         return "";
      end if;
      return Names.To_String (S.Set_Keys (F));
   end Set_Key;

   function In_Range (Sl : Data.Slot; V : Long_Float) return Boolean is
     (Is_Finite (V)
      and then (case Sl.Kind is
                   when Data.Positive_Open   => V > 0.0,
                   when Data.Negative_Closed => V <= 0.0,
                   when Data.Closed          => V >= Sl.Lo and then V <= Sl.Hi));

   function Call_Error (Kind : Error_Kind) return Config_Result is
     ((Error => (Kind => Kind, others => 0), Applied => 0));

   procedure Set
     (S      : in out Settings_Record;
      Key    : String;
      Item   : Long_Float;
      Std    : Long_Float := 0.0;
      Result : out Config_Result)
   is
      T : constant Target := Resolve (Key);
   begin
      case T.Kind is
         when Sd_Slot =>
            if not Is_Finite (Item) or else Item < 0.0 then
               Result := Call_Error (Negative_Std_Dev);
               return;
            end if;
            S.Sds (T.Slot) := Item;
         when Value_Slot =>
            if not In_Range (Data.Slots (T.Slot), Item) then
               Result := Call_Error (Out_Of_Range);
               return;
            end if;
            if not Is_Finite (Std) or else Std < 0.0 then
               Result := Call_Error (Negative_Std_Dev);
               return;
            end if;
            S.Values (T.Slot) := Item;
            S.Sds (T.Slot) := Std;
         when others =>
            Result := Call_Error (Unknown_Key);
            return;
      end case;
      Result := (others => <>);
   end Set;

   --  Replace a whole named set. False when the field has no such set.
   function Select_Named
     (S : in out Settings_Record; Field : Data.Set_Field; Key : String)
      return Boolean
   is
      Found : Boolean := False;
   begin
      for R of Data.Rows loop
         if R.Field = Field and then R.Set_Key.all = Key then
            S.Values (R.Slot) := R.Value;
            S.Sds (R.Slot) := R.Sd;
            Found := True;
         end if;
      end loop;
      if Found then
         S.Set_Keys (Field) := Names.To_Bounded_String (Key);
      end if;
      return Found;
   end Select_Named;

   procedure Set_Named
     (S      : in out Settings_Record;
      Key    : String;
      Name   : String;
      Result : out Config_Result)
   is
      F : constant Data.Field_Id := Find_Set (Key, False);
   begin
      if F = Data.None then
         Result := Call_Error (Unknown_Key);
      elsif Select_Named (S, F, Name) then
         Result := (others => <>);
      else
         Result := Call_Error (Unknown_Set);
      end if;
   end Set_Named;

   function Validate (S : Settings_Record) return Config_Result is
   begin
      for I in Data.Slots'Range loop
         if not In_Range (Data.Slots (I), S.Values (I)) then
            return Call_Error (Out_Of_Range);
         end if;
         if not Is_Finite (S.Sds (I)) or else S.Sds (I) < 0.0 then
            return Call_Error (Negative_Std_Dev);
         end if;
      end loop;
      return (others => <>);
   end Validate;

   ---------------------------------------------------------------
   --  Numbers
   ---------------------------------------------------------------

   function Is_Digit (C : Character) return Boolean is (C in '0' .. '9');

   function All_Digits (T : String) return Boolean is
     (T'Length > 0 and then (for all C of T => Is_Digit (C)));

   --  The text of a decimal number: an optional sign, digits with an
   --  optional point, an optional exponent. No other form.
   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "one flat case on the characters of a decimal number");
   procedure Parse_Decimal (T : String; Ok : out Boolean; V : out Long_Float)
   is
      I      : Natural := T'First;
      Neg    : Boolean := False;
      Int_F  : Natural;
      Int_L  : Natural;
      Frac_F : Natural := 1;
      Frac_L : Natural := 0;
      Exp_F  : Natural := 1;
      Exp_L  : Natural := 0;
      Exp_S  : Character := '+';
   begin
      Ok := False;
      V := 0.0;
      if I <= T'Last and then T (I) in '+' | '-' then
         Neg := T (I) = '-';
         I := I + 1;
      end if;
      Int_F := I;
      while I <= T'Last and then Is_Digit (T (I)) loop
         I := I + 1;
      end loop;
      Int_L := I - 1;
      if I <= T'Last and then T (I) = '.' then
         I := I + 1;
         Frac_F := I;
         while I <= T'Last and then Is_Digit (T (I)) loop
            I := I + 1;
         end loop;
         Frac_L := I - 1;
      end if;
      if Int_L < Int_F and then Frac_L < Frac_F then
         return;  --  no digit
      end if;
      if I <= T'Last and then T (I) in 'e' | 'E' then
         I := I + 1;
         if I <= T'Last and then T (I) in '+' | '-' then
            Exp_S := T (I);
            I := I + 1;
         end if;
         Exp_F := I;
         while I <= T'Last and then Is_Digit (T (I)) loop
            I := I + 1;
         end loop;
         Exp_L := I - 1;
         if Exp_L < Exp_F then
            return;
         end if;
      end if;
      if I <= T'Last then
         return;
      end if;
      declare
         Int_Part  : constant String :=
           (if Int_L >= Int_F then T (Int_F .. Int_L) else "0");
         Frac_Part : constant String :=
           (if Frac_L >= Frac_F then T (Frac_F .. Frac_L) else "0");
         Exp_Part  : constant String :=
           (if Exp_L >= Exp_F then "E" & Exp_S & T (Exp_F .. Exp_L) else "");
         Text      : constant String :=
           Int_Part & "." & Frac_Part & Exp_Part;
      begin
         V := Long_Float'Value (Text);
         if not Is_Finite (V) then
            return;
         end if;
         if Neg then
            V := -V;
         end if;
         Ok := True;
      exception
         when Constraint_Error =>
            V := 0.0;
            Ok := False;
      end;
   end Parse_Decimal;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   --  The integer of a digit text; False when it is above 2**53.
   procedure Parse_Size
     (T : String; Ok : out Boolean; N : out Long_Long_Integer)
   is
      F : Natural := T'First;
   begin
      Ok := False;
      N := 0;
      while F < T'Last and then T (F) = '0' loop
         F := F + 1;
      end loop;
      if T'Last - F + 1 > 16 then
         return;
      end if;
      N := Long_Long_Integer'Value (T (F .. T'Last));
      Ok := N <= Limit;
   end Parse_Size;

   procedure Make_Fraction
     (Num, Den : Long_Long_Integer; Ok : out Boolean; V : out Long_Float) is
   begin
      Ok := Den >= 1 and then Den <= Limit and then abs Num <= Limit;
      V := (if Ok then Long_Float (Num) / Long_Float (Den) else 0.0);
   end Make_Fraction;

   --  A fraction p/q (spec/exact.md section 4) or a decimal.
   procedure Parse_Number (T : String; Ok : out Boolean; V : out Long_Float) is
      Slash : constant Natural := Ada.Strings.Fixed.Index (T, "/");
   begin
      if Slash = 0 then
         Parse_Decimal (T, Ok, V);
         return;
      end if;
      declare
         P_First : Natural := T'First;
         Neg     : Boolean := False;
         Q       : constant String := T (Slash + 1 .. T'Last);
         Good    : Boolean;
         Num, Den : Long_Long_Integer;
      begin
         if P_First < Slash and then T (P_First) in '+' | '-' then
            Neg := T (P_First) = '-';
            P_First := P_First + 1;
         end if;
         Ok := False;
         V := 0.0;
         if not All_Digits (T (P_First .. Slash - 1)) or else not All_Digits (Q)
         then
            return;
         end if;
         Parse_Size (T (P_First .. Slash - 1), Good, Num);
         if not Good then
            return;
         end if;
         Parse_Size (Q, Good, Den);
         if not Good then
            return;
         end if;
         Make_Fraction ((if Neg then -Num else Num), Den, Ok, V);
      end;
   end Parse_Number;

   procedure Set_Fraction
     (S      : in out Settings_Record;
      Key    : String;
      Num    : Long_Long_Integer;
      Den    : Long_Long_Integer;
      Result : out Config_Result)
   is
      T  : constant Target := Resolve (Key);
      Ok : Boolean;
      V  : Long_Float;
   begin
      if T.Kind not in Value_Slot | Sd_Slot then
         Result := Call_Error (Unknown_Key);
         return;
      end if;
      Make_Fraction (Num, Den, Ok, V);
      if not Ok then
         Result := Call_Error (Bad_Number);
         return;
      end if;
      Set (S, Key, V, 0.0, Result);
   end Set_Fraction;

   ---------------------------------------------------------------
   --  Text reading
   ---------------------------------------------------------------

   function Is_Blank_Char (C : Character) return Boolean is
     (C in ' ' | HT | CR | LF | Ada.Characters.Latin_1.VT
         | Ada.Characters.Latin_1.FF);

   function Trim_End_Spaces (T : String; F, L : Natural) return Natural is
      E : Natural := L;
   begin
      while E >= F and then T (E) = ' ' loop
         E := E - 1;
      end loop;
      return E;
   end Trim_End_Spaces;

   --  The next line of T (T'First = 1). LE excludes LF and a CR before it.
   procedure Next_Line
     (T : String; Pos : in out Natural; No : in out Natural;
      LS, LE : out Natural; More : out Boolean) is
   begin
      More := Pos <= T'Last;
      LS := Pos;
      LE := Pos - 1;
      if not More then
         return;
      end if;
      declare
         I : Natural := Pos;
      begin
         while I <= T'Last and then T (I) /= LF loop
            I := I + 1;
         end loop;
         LE := I - 1;
         Pos := I + 1;
      end;
      if LE >= LS and then T (LE) = CR then
         LE := LE - 1;
      end if;
      No := No + 1;
   end Next_Line;

   --  The last index of the line without its comment and trailing spaces.
   function Strip_Comment (T : String; F, L : Natural) return Natural is
      Quote : Character := ASCII.NUL;
   begin
      for I in F .. L loop
         declare
            C    : constant Character := T (I);
            Prev : constant Character := (if I = F then ' ' else T (I - 1));
         begin
            if Quote /= ASCII.NUL then
               if C = Quote then
                  Quote := ASCII.NUL;
               end if;
            elsif (C = '"' or else C = ''')
              and then (I = F or else Prev in ' ' | ':')
            then
               Quote := C;
            elsif C = '#' and then (I = F or else Prev = ' ') then
               return Trim_End_Spaces (T, F, I - 1);
            end if;
         end;
      end loop;
      return Trim_End_Spaces (T, F, L);
   end Strip_Comment;

   --  Split "key: rest" at the first colon followed by a space or the end.
   procedure Split_Pair
     (T : String; F, L : Natural;
      Found : out Boolean; Key_L : out Natural; Rest_F : out Natural) is
   begin
      Found := False;
      Key_L := F - 1;
      Rest_F := L + 1;
      for I in F .. L loop
         if T (I) = ':' and then (I = L or else T (I + 1) = ' ') then
            Found := True;
            Key_L := Trim_End_Spaces (T, F, I - 1);
            Rest_F := I + 1;
            while Rest_F <= L and then T (Rest_F) = ' ' loop
               Rest_F := Rest_F + 1;
            end loop;
            return;
         end if;
      end loop;
   end Split_Pair;

   function Is_Item (T : String; F, L : Natural) return Boolean is
     ((L = F and then T (F) = '-')
      or else (L > F and then T (F) = '-' and then T (F + 1) = ' '));

   function Is_Word (T : String) return Boolean is
     (T'Length > 0
      and then (for all C of T =>
                  C in 'a' .. 'z' | 'A' .. 'Z' | '0' .. '9'
                     | '_' | '.' | '+' | '-'));

   ---------------------------------------------------------------
   --  One key: value
   ---------------------------------------------------------------

   procedure Unquote
     (C : in out Context; Raw : String; Val : Place;
      First, Last : out Natural) is
   begin
      First := Raw'First;
      Last := Raw'Last;
      if Raw'Length = 0 then
         return;
      end if;
      case Raw (Raw'First) is
         when '"' | ''' =>
            if Raw'Length >= 2 and then Raw (Raw'Last) = Raw (Raw'First) then
               First := Raw'First + 1;
               Last := Raw'Last - 1;
            else
               Raise_At (C, Bad_Syntax, Val);
            end if;
         when '[' | '{' | '&' | '*' | '!' | '|' | '>' | '?' | '%' | '@'
            | '`' =>
            Raise_At (C, Not_Supported, Val);
         when '-' =>
            if Raw'Length = 1 or else Raw (Raw'First + 1) = ' ' then
               Raise_At (C, Not_Supported, Val);
            end if;
            if Ada.Strings.Fixed.Index (Raw, ": ") > 0 then
               Raise_At (C, Bad_Syntax, Val);
            end if;
         when others =>
            if Ada.Strings.Fixed.Index (Raw, ": ") > 0 then
               Raise_At (C, Bad_Syntax, Val);
            end if;
      end case;
   end Unquote;

   procedure Apply_Leaf
     (S : in out Settings_Record; C : in out Context;
      Field, Name, Raw : String; Key, Val : Place)
   is
      T : constant Target := Find_Target (Field, Name, C.CI);
      First, Last : Natural;
      Ok : Boolean;
      V  : Long_Float;
   begin
      if T.Kind = No_Target then
         Raise_At (C, Unknown_Key, Key);
      end if;
      if C.Check_Dup and then C.Phase = 0 then
         declare
            Dup : Boolean;
         begin
            case T.Kind is
               when Select_Set =>
                  Dup := C.Seen_Set (T.Field);
                  C.Seen_Set (T.Field) := True;
               when Value_Slot =>
                  Dup := C.Seen_Value (T.Slot);
                  C.Seen_Value (T.Slot) := True;
               when others =>
                  Dup := C.Seen_Sd (T.Slot);
                  C.Seen_Sd (T.Slot) := True;
            end case;
            if Dup then
               Raise_At (C, Duplicate_Key, Key);
            end if;
         end;
      end if;
      Unquote (C, Raw, Val, First, Last);
      declare
         Text : constant String := Raw (First .. Last);
      begin
         case T.Kind is
            when Select_Set =>
               if not Is_Word (Text) then
                  Raise_At (C, Bad_Syntax, Val);
               end if;
               if C.Phase = 0 and then not Select_Named (S, T.Field, Text) then
                  Raise_At (C, Unknown_Set, Val);
               end if;
            when Value_Slot =>
               Parse_Number (Text, Ok, V);
               if not Ok then
                  Raise_At (C, Bad_Number, Val);
               end if;
               if not In_Range (Data.Slots (T.Slot), V) then
                  Raise_At (C, Out_Of_Range, Val);
               end if;
               if C.Phase = 1 then
                  S.Values (T.Slot) := V;
                  S.Sds (T.Slot) := 0.0;
               end if;
            when others =>
               Parse_Number (Text, Ok, V);
               if not Ok then
                  Raise_At (C, Bad_Number, Val);
               end if;
               if V < 0.0 then
                  Raise_At (C, Negative_Std_Dev, Val);
               end if;
               if C.Phase = 2 then
                  S.Sds (T.Slot) := V;
               end if;
         end case;
      end;
   end Apply_Leaf;

   ---------------------------------------------------------------
   --  The .yml form
   ---------------------------------------------------------------

   type Pending is record
      Set : Boolean := False;
      At_Place : Place;
   end record;

   type Yaml_State is record
      In_Section      : Boolean := False;
      Section_Seen    : Boolean := False;
      Doc_Start       : Boolean := False;
      Content_Seen    : Boolean := False;
      Have_I1         : Boolean := False;
      I1              : Natural := 0;
      Have_I2         : Boolean := False;
      I2              : Natural := 0;
      Parent          : Data.Field_Id := Data.None;
      Pending1        : Pending;
      Pending2        : Pending;
      Count           : Natural := 0;
   end record;

   procedure Check_Pending (C : in out Context; Y : Yaml_State) is
   begin
      if Y.Pending2.Set then
         Raise_At (C, Bad_Syntax, Y.Pending2.At_Place);
      elsif Y.Pending1.Set then
         Raise_At (C, Bad_Syntax, Y.Pending1.At_Place);
      end if;
   end Check_Pending;

   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "one flat case on the forms of a YAML line");
   procedure Yaml_Line
     (T : String; S : in out Settings_Record; C : in out Context;
      Y : in out Yaml_State; No, LS, LE : Natural)
   is
      Ind : Natural := 0;
   begin
      if (for all Ch of T (LS .. LE) => Is_Blank_Char (Ch)) then
         return;
      end if;
      while LS + Ind <= LE and then T (LS + Ind) = ' ' loop
         Ind := Ind + 1;
      end loop;
      if LS + Ind <= LE and then T (LS + Ind) = HT then
         if Y.In_Section then
            Raise_At (C, Bad_Syntax,
                      (No, LS - 1 + Ind, LS + Ind));
         end if;
         return;
      end if;
      declare
         CF    : constant Natural := LS + Ind;
         CL    : constant Natural := Strip_Comment (T, CF, LE);
         Found : Boolean;
         Key_L, Rest_F : Natural;
      begin
         if CL < CF then
            return;
         end if;
         declare
            At_Off : constant Natural := CF - 1;
            Whole  : constant Place := (No, At_Off, At_Off + CL - CF + 1);
         begin
            if Ind = 0 then
               if T (CF .. CL) = "---" then
                  if Y.Content_Seen or else Y.Doc_Start then
                     Raise_At (C, Bad_Syntax, Whole);
                  end if;
                  Y.Doc_Start := True;
                  return;
               end if;
               Y.Content_Seen := True;
               Check_Pending (C, Y);
               Y.Have_I1 := False;
               Y.Have_I2 := False;
               Y.Parent := Data.None;
               Y.Pending1.Set := False;
               Y.Pending2.Set := False;
               if Is_Item (T, CF, CL) then
                  if Y.In_Section then
                     Raise_At (C, Not_Supported, Whole);
                  end if;
                  return;
               end if;
               Split_Pair (T, CF, CL, Found, Key_L, Rest_F);
               if not Found then
                  Raise_At (C, Bad_Syntax, Whole);
               end if;
               Y.In_Section := False;
               if T (CF .. Key_L) = Section then
                  if Y.Section_Seen then
                     Raise_At (C, Duplicate_Section,
                               (No, At_Off, At_Off + Key_L - CF + 1));
                  end if;
                  Y.Section_Seen := True;
                  Y.In_Section := True;
                  if Rest_F <= CL then
                     Raise_At
                       (C,
                        (if T (Rest_F) in '{' | '[' then Not_Supported
                         else Bad_Syntax),
                        (No, Rest_F - 1, CL));
                  end if;
               end if;
               return;
            end if;
            Y.Content_Seen := True;
            if not Y.In_Section then
               return;
            end if;
            if Is_Item (T, CF, CL) then
               Raise_At (C, Not_Supported, Whole);
            end if;
            if not Y.Have_I1 then
               Y.Have_I1 := True;
               Y.I1 := Ind;
            end if;
            if Ind < Y.I1 then
               Raise_At (C, Bad_Syntax, Whole);
            end if;
            Split_Pair (T, CF, CL, Found, Key_L, Rest_F);
            if not Found then
               Raise_At (C, Bad_Syntax, Whole);
            end if;
            declare
               Key       : constant String := T (CF .. Key_L);
               Rest      : constant String := T (Rest_F .. CL);
               Key_Place : constant Place :=
                 (No, At_Off, At_Off + Key'Length);
               Val_Place : constant Place :=
                 (No, Rest_F - 1, Rest_F - 1 + Rest'Length);
               Field, Name : Unbounded_String;
            begin
               if Ind = Y.I1 then
                  Check_Pending (C, Y);
                  Y.Have_I2 := False;
                  Y.Parent := Data.None;
                  Y.Pending1.Set := False;
                  Y.Pending2.Set := False;
                  if Rest = "" and then Find_Set (Key, False) /= Data.None
                  then
                     Y.Parent := Find_Set (Key, False);
                     Y.Pending1 := (True, Key_Place);
                     return;
                  end if;
                  Split_Key (Key, Field, Name);
                  Apply_Leaf (S, C, To_String (Field), To_String (Name),
                              Rest, Key_Place, Val_Place);
                  Y.Count := Y.Count + 1;
                  return;
               end if;
               if Y.Parent = Data.None then
                  Raise_At (C, Bad_Syntax, Whole);
               end if;
               if not Y.Have_I2 then
                  Y.Have_I2 := True;
                  Y.I2 := Ind;
               end if;
               if Ind > Y.I2 then
                  Raise_At (C, Too_Deep, Whole);
               end if;
               if Ind < Y.I2 then
                  Raise_At (C, Bad_Syntax, Whole);
               end if;
               Y.Pending1.Set := False;
               if Y.Pending2.Set then
                  Raise_At (C, Bad_Syntax, Y.Pending2.At_Place);
               end if;
               if Rest = "" then
                  Y.Pending2 := (True, Key_Place);
                  return;
               end if;
               Apply_Leaf (S, C, Field_Name (Y.Parent), Key, Rest,
                           Key_Place, Val_Place);
               Y.Count := Y.Count + 1;
            end;
         end;
      end;
   end Yaml_Line;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Yaml_Pass
     (T : String; S : in out Settings_Record; C : in out Context)
      return Natural
   is
      Y   : Yaml_State;
      Pos : Natural := 1;
      No  : Natural := 0;
      LS, LE : Natural;
      More : Boolean;
   begin
      loop
         Next_Line (T, Pos, No, LS, LE, More);
         exit when not More;
         Yaml_Line (T, S, C, Y, No, LS, LE);
      end loop;
      Check_Pending (C, Y);
      return Y.Count;
   end Yaml_Pass;

   ---------------------------------------------------------------
   --  The .env form
   ---------------------------------------------------------------

   procedure Env_Leaf
     (S : in out Settings_Record; C : in out Context;
      Key, Item : String; KP, VP : Place)
   is
      Sep : constant Natural := Ada.Strings.Fixed.Index (Key, "__");
   begin
      if Sep = 0 then
         Apply_Leaf (S, C, "", Key, Item, KP, VP);
      else
         Apply_Leaf (S, C, Key (Key'First .. Sep - 1),
                     Key (Sep + 2 .. Key'Last), Item, KP, VP);
      end if;
   end Env_Leaf;

   pragma Annotate (gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "one flat case on the forms of an environment name");
   function Env_Pass
     (T : String; S : in out Settings_Record; C : in out Context)
      return Natural
   is
      Count : Natural := 0;
      Pos   : Natural := 1;
      No    : Natural := 0;
      LS, LE : Natural;
      More  : Boolean;
   begin
      loop
         Next_Line (T, Pos, No, LS, LE, More);
         exit when not More;
         declare
            BF : Natural := LS;
            BL : Natural := LE;
         begin
            while BF <= BL and then Is_Blank_Char (T (BF)) loop
               BF := BF + 1;
            end loop;
            while BL >= BF and then Is_Blank_Char (T (BL)) loop
               BL := BL - 1;
            end loop;
            if BF <= BL and then T (BF) /= '#' then
               if BL - BF + 1 >= 7 and then T (BF .. BF + 6) = "export " then
                  BF := BF + 7;
                  while BF <= BL and then Is_Blank_Char (T (BF)) loop
                     BF := BF + 1;
                  end loop;
               end if;
               if BL - BF + 1 >= Prefix'Length
                 and then T (BF .. BF + Prefix'Length - 1) = Prefix
               then
                  declare
                     Eq : Natural := BF;
                  begin
                     while Eq <= BL and then T (Eq) /= '=' loop
                        Eq := Eq + 1;
                     end loop;
                     if Eq > BL then
                        Raise_At (C, Bad_Syntax, (No, BF - 1, BL));
                     end if;
                     declare
                        NL : Natural := Eq - 1;
                        VF : Natural := Eq + 1;
                     begin
                        while NL >= BF and then Is_Blank_Char (T (NL)) loop
                           NL := NL - 1;
                        end loop;
                        while VF <= BL and then Is_Blank_Char (T (VF)) loop
                           VF := VF + 1;
                        end loop;
                        Env_Leaf
                          (S, C, T (BF + Prefix'Length .. NL), T (VF .. BL),
                           (No, BF - 1, NL), (No, VF - 1, BL));
                        Count := Count + 1;
                     end;
                  end;
               end if;
            end if;
         end;
      end loop;
      return Count;
   end Env_Pass;
   pragma Annotate (gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   ---------------------------------------------------------------
   --  The public apply functions
   ---------------------------------------------------------------

   procedure Apply_Text
     (S : in out Settings_Record; Text : String; Is_Env : Boolean;
      Result : out Config_Result)
   is
      T     : constant String (1 .. Text'Length) := Text;
      Work  : Settings_Record := S;
      Count : Natural := 0;
      C     : Context;
   begin
      for Phase in 0 .. 2 loop
         C := (Phase => Phase, Check_Dup => not Is_Env, CI => Is_Env,
               others => <>);
         declare
            N : constant Natural :=
              (if Is_Env then Env_Pass (T, Work, C)
               else Yaml_Pass (T, Work, C));
         begin
            if Phase = 0 then
               Count := N;
            end if;
         end;
      end loop;
      S := Work;
      Result := (Error => (others => <>), Applied => Count);
   exception
      when Fail =>
         Result := (Error => C.Err, Applied => 0);
   end Apply_Text;

   procedure Apply_Yaml
     (S : in out Settings_Record; Text : String; Result : out Config_Result) is
   begin
      Apply_Text (S, Text, False, Result);
   end Apply_Yaml;

   procedure Apply_Env_Text
     (S : in out Settings_Record; Text : String; Result : out Config_Result) is
   begin
      Apply_Text (S, Text, True, Result);
   end Apply_Env_Text;

   pragma Annotate (gnatcheck, Exempt_On, "Unassigned_OUT_Parameters",
                    "Used is set before the first test that can end the call");
   procedure Apply_Env_Var
     (S      : in out Settings_Record;
      Name   : String;
      Item   : String;
      Used   : out Boolean;
      Result : out Config_Result)
   is
      Work : Settings_Record := S;
      C    : Context;
      Lead : Natural := 0;
      Last : Natural := Item'Last;
   begin
      Result := (others => <>);
      Used := Name'Length >= Prefix'Length
        and then Name (Name'First .. Name'First + Prefix'Length - 1) = Prefix;
      if not Used then
         return;
      end if;
      while Item'First + Lead <= Item'Last
        and then Is_Blank_Char (Item (Item'First + Lead))
      loop
         Lead := Lead + 1;
      end loop;
      while Last >= Item'First + Lead and then Is_Blank_Char (Item (Last)) loop
         Last := Last - 1;
      end loop;
      declare
         Key : constant String := Name (Name'First + Prefix'Length .. Name'Last);
         Val : constant String := Item (Item'First + Lead .. Last);
         KP  : constant Place := (0, Prefix'Length, Name'Length);
         VP  : constant Place := (0, Lead, Last - Item'First + 1);
      begin
         for Phase in 0 .. 2 loop
            C := (Phase => Phase, Check_Dup => False, CI => True,
                  others => <>);
            Env_Leaf (Work, C, Key, Val, KP, VP);
         end loop;
      end;
      S := Work;
   exception
      when Fail =>
         Result := (Error => C.Err, Applied => 0);
   end Apply_Env_Var;
   pragma Annotate (gnatcheck, Exempt_Off, "Unassigned_OUT_Parameters");

   procedure Apply_Environment
     (S : in out Settings_Record; Result : out Config_Result)
   is
      Text : Unbounded_String;
      procedure Visit (Name, Item : String) is
      begin
         if Name'Length >= Prefix'Length
           and then Name (Name'First .. Name'First + Prefix'Length - 1) = Prefix
         then
            Append (Text, Name & "=" & Item & LF);
         end if;
      end Visit;
   begin
      Ada.Environment_Variables.Iterate (Visit'Access);
      Apply_Text (S, To_String (Text), True, Result);
   end Apply_Environment;

   procedure From_Yaml
     (Text : String; S : out Settings_Record; Result : out Config_Result) is
   begin
      Set_Default (S);
      Apply_Yaml (S, Text, Result);
   end From_Yaml;

   procedure Load_File
     (S      : in out Settings_Record;
      Path   : String;
      Result : out Config_Result)
   is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      Apply_Yaml (S, To_String (Text), Result);
   exception
      when Ada.IO_Exceptions.Name_Error | Ada.IO_Exceptions.Use_Error
         | Ada.IO_Exceptions.Status_Error | Ada.IO_Exceptions.Data_Error =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         Result := Call_Error (Bad_Syntax);
   end Load_File;

   ---------------------------------------------------------------
   --  Written text
   ---------------------------------------------------------------

   --  The shortest text that gives V back.
   function Image (V : Long_Float) return String is
      Buf : String (1 .. 48);
   begin
      if V = Long_Float'Floor (V) and then abs V < 1.0E15 then
         return Ada.Strings.Fixed.Trim
           (Long_Long_Integer'Image (Long_Long_Integer (V)),
            Ada.Strings.Both);
      end if;
      for Digits_Used in 1 .. 17 loop
         Ada.Long_Float_Text_IO.Put
           (Buf, V, Aft => Natural'Max (Digits_Used - 1, 1), Exp => 2);
         declare
            Text : constant String :=
              Lower (Ada.Strings.Fixed.Trim (Buf, Ada.Strings.Both));
         begin
            if Digits_Used = 17 or else Long_Float'Value (Text) = V then
               return Text;
            end if;
         end;
      end loop;
      return "0";
   end Image;

   function Yaml (S : Settings_Record) return String is
      Text : Unbounded_String;

      procedure Coef (I : Positive; Indent : String) is
         Sl : constant Data.Slot := Data.Slots (I);
         Nm : constant String := Sl.Name.all;
      begin
         Append (Text, Indent & Nm & ": " & Image (S.Values (I))
                 & "   # " & Sl.Cite.all & LF);
         if S.Sds (I) /= 0.0 then
            Append (Text, Indent & Nm & "_sd: " & Image (S.Sds (I))
                    & "   # " & Sl.Cite.all & LF);
         end if;
      end Coef;
   begin
      Append (Text, Section & ":" & LF);
      for Info of Data.Info_Table loop
         declare
            Key : constant String := Info.Key.all;
            F   : constant Data.Field_Id := Find_Set (Key, False);
         begin
            if F /= Data.None then
               declare
                  Set_Name : constant String := Names.To_String (S.Set_Keys (F));
               begin
                  Append (Text, "  " & Key & ":   # " & Set_Name & LF);
                  Append (Text, "    set: " & Set_Name & "   # " & Set_Name & LF);
               end;
               for I in Data.Slots'Range loop
                  if Data.Slots (I).Field = F then
                     Coef (I, "    ");
                  end if;
               end loop;
            else
               Coef (Find_Slot ("", Key, False), "  ");
            end if;
         end;
      end loop;
      return To_String (Text);
   end Yaml;

   function Fingerprint (S : Settings_Record) return Fingerprint_Value is
      H : Fingerprint_Value := 16#CBF2_9CE4_8422_2325#;
   begin
      for Ch of Yaml (S) loop
         H := (H xor Fingerprint_Value (Character'Pos (Ch)))
           * 16#0000_0100_0000_01B3#;
      end loop;
      return H;
   end Fingerprint;

   function Info_Count return Natural is (Data.Info_Count);

   function Info (Index : Positive) return Data.Info_Record is
     (Data.Info_Table (Index));

   function Describe (Index : Positive) return String is
      I : constant Data.Info_Record := Data.Info_Table (Index);
   begin
      return I.Key.all
        & (if I.Unit.all = "" then "" else " (" & I.Unit.all & ")")
        & ": " & I.Text.all & " Source: " & I.Citation.all
        & (if I.Locator.all = "" then "" else ", " & I.Locator.all)
        & (if I.Exact then " [exact]" else "");
   end Describe;

end Ricemath_Machdesign.Settings;
