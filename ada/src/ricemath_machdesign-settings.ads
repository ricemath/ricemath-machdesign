--  The settings of the library: the default values of the cited constants,
--  and the ways to change them. The format is in spec/settings.md. No
--  function raises an exception for a bad input; a function that can fail
--  gives a Config_Result with the kind, the line and the byte range.
with Ricemath_Machdesign.Settings_Data;

package Ricemath_Machdesign.Settings is

   package Data renames Ricemath_Machdesign.Settings_Data;

   type Error_Kind is
     (No_Error, Unknown_Key, Unknown_Set, Bad_Number, Out_Of_Range,
      Negative_Std_Dev, Bad_Syntax, Too_Deep, Duplicate_Key,
      Duplicate_Section, Not_Supported);

   type Config_Error is record
      Kind  : Error_Kind := No_Error;
      Line  : Natural := 0;  --  first line is 1; 0 for a call of Set
      Start : Natural := 0;  --  byte range (from 0, end not included)
      Stop  : Natural := 0;
   end record;

   function Message (Kind : Error_Kind) return String;
   --  Plain text of a kind; empty for No_Error.

   type Config_Result is record
      Error   : Config_Error;
      Applied : Natural := 0;  --  lines applied (Apply_* functions)
   end record;

   function Succeeded (R : Config_Result) return Boolean is
     (R.Error.Kind = No_Error);

   type Settings_Record is record
      Values   : Data.Value_Array := [others => 0.0];
      Sds      : Data.Value_Array := [others => 0.0];
      Set_Keys : Data.Key_Array := Data.Default_Keys;
   end record;
   --  Use Default to make a value. A user can write any number into
   --  Values; Validate and each function with settings check them.

   function Default return Settings_Record;
   --  The built-in defaults (codata2022, nasa_rp1123, nasa_rp1123_endurance,
   --  and the choices of spec/settings.tsv). Also Set_Default.

   procedure Set_Default (S : out Settings_Record);

   type Measured is record
      Found : Boolean := False;
      Value : Long_Float := 0.0;
   end record;

   function Get (S : Settings_Record; Key : String) return Measured;
   --  Read by key: "name", "field.coefficient", or the same with "_sd"
   --  (Value is then the standard deviation).

   function Value (S : Settings_Record; Key : String) return Long_Float;
   --  Get without the flag; 0.0 for an unknown key.

   function Set_Key (S : Settings_Record; Field : String) return String;
   --  The key of the set that a set field holds now; empty for no field.

   procedure Set
     (S      : in out Settings_Record;
      Key    : String;
      Item   : Long_Float;
      Std    : Long_Float := 0.0;
      Result : out Config_Result);
   --  With a key that ends in "_sd" only the standard deviation changes
   --  (Item is the new one). S stays as it was after an error.

   procedure Set_Fraction
     (S      : in out Settings_Record;
      Key    : String;
      Num    : Long_Long_Integer;
      Den    : Long_Long_Integer;
      Result : out Config_Result);
   --  An exact value Num/Den (standard deviation 0); see spec/exact.md.

   procedure Set_Named
     (S      : in out Settings_Record;
      Key    : String;
      Name   : String;
      Result : out Config_Result);
   --  Select a named set for a set field.

   function Validate (S : Settings_Record) return Config_Result;
   --  Each value is finite and in its range.

   function Is_Valid (S : Settings_Record) return Boolean is
     (Succeeded (Validate (S)));

   procedure Apply_Yaml
     (S      : in out Settings_Record;
      Text   : String;
      Result : out Config_Result);
   --  The section "machdesign" of a .yml text; Result.Applied is the number
   --  of "key: value" lines. S stays as it was after an error.

   procedure Apply_Env_Text
     (S      : in out Settings_Record;
      Text   : String;
      Result : out Config_Result);
   --  The text of a .env file (names RICEMATH_MACHDESIGN_*).

   procedure Apply_Env_Var
     (S      : in out Settings_Record;
      Name   : String;
      Item   : String;
      Used   : out Boolean;
      Result : out Config_Result);
   --  One environment variable; Used is False when the name is not for this
   --  library.

   procedure Apply_Environment
     (S : in out Settings_Record; Result : out Config_Result);
   --  Every variable RICEMATH_MACHDESIGN_* of the process environment.

   procedure From_Yaml
     (Text : String; S : out Settings_Record; Result : out Config_Result);
   --  The defaults, then Apply_Yaml.

   procedure Load_File
     (S      : in out Settings_Record;
      Path   : String;
      Result : out Config_Result);
   --  Read a .yml file and apply it. An unreadable file gives Bad_Syntax
   --  with line 0.

   function Yaml (S : Settings_Record) return String;
   --  The full settings as config text (spec/settings.md section 3.3).

   type Fingerprint_Value is mod 2 ** 64;
   function Fingerprint (S : Settings_Record) return Fingerprint_Value;
   --  FNV-1a (64 bit) of the bytes of Yaml (S). It is not a security hash.

   function Info_Count return Natural;
   function Info (Index : Positive) return Data.Info_Record;
   --  The description of each numeric and set field, in the order of
   --  spec/settings.tsv.

   function Describe (Index : Positive) return String;
   --  One line of text for Info (Index).

end Ricemath_Machdesign.Settings;
