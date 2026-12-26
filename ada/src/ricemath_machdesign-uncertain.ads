--  Uncertain numbers of spec/uncertainty.md: a value with a standard
--  deviation, the propagation of the standard deviations (with a correlation
--  matrix) and the forward-mode derivatives that the modules share.
with Ada.Strings.Bounded;

package Ricemath_Machdesign.Uncertain is

   package Texts is new Ada.Strings.Bounded.Generic_Bounded_Length (Max => 48);

   Max_Inputs : constant := 9;
   --  The largest number of inputs of one function.

   type Vector is array (Positive range <>) of Long_Float;
   type Matrix is array (Positive range <>, Positive range <>) of Long_Float;

   No_Correlation : constant Matrix (1 .. 0, 1 .. 0) := [others => [others => 0.0]];
   --  The default of the correlation argument: the inputs are independent.

   type Measured is record
      Value   : Long_Float := 0.0;
      Std_Dev : Long_Float := 0.0;  --  0 means an exact number
   end record;

   type Measured_Tensor is record
      XX, YY, ZZ : Measured;  --  normal stresses, Pa
      XY, YZ, ZX : Measured;  --  shear stresses, Pa
   end record;

   function Exact (Value : Long_Float) return Measured is (Value, 0.0);

   type Uncertain_Status is
     (Ok, Out_Of_Range, Not_Finite, Bad_Setting,
      Bad_Std_Dev, Bad_Correlation, Unavailable);
   --  The first four are the plain statuses of Status_Kind, in its order.

   type Warning_Kind is (No_Warning, Near_Limit, Outside_Calibration);

   type Uncertain_Result is record
      Status   : Uncertain_Status := Ok;
      Argument : Texts.Bounded_String := Texts.Null_Bounded_String;
      Reason   : Texts.Bounded_String := Texts.Null_Bounded_String;
      Value    : Long_Float := 0.0;
      Std_Dev  : Long_Float := 0.0;
      Warning  : Warning_Kind := No_Warning;
      Warning_Input : Texts.Bounded_String := Texts.Null_Bounded_String;
   end record;

   type Propagated is record
      Output   : Uncertain_Result;
      Count    : Natural := 0;
      Gradient : Vector (1 .. Max_Inputs) := [others => 0.0];
      --  Entries 1 .. Count are the partial derivatives of the inputs.
   end record;

   function Succeeded (R : Uncertain_Result) return Boolean is
     (R.Status = Ok);

   function Message (R : Uncertain_Result) return String;
   --  Plain text of an error; empty for Ok.

   --  A seam is a place where the formula changes: G = 0 there.
   type Seam is record
      Active : Boolean := False;
      G      : Long_Float := 0.0;
      Grad   : Vector (1 .. Max_Inputs) := [others => 0.0];
      Name   : Texts.Bounded_String := Texts.Null_Bounded_String;
   end record;
   type Seam_List is array (1 .. 4) of Seam;

   --  The value and the derivatives of a function at one point.
   type Eval is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Count    : Natural := 0;
      No_Load  : Boolean := False;
      No_Failure : Boolean := False;  --  no failure expected: no result
      Value    : Long_Float := 0.0;
      Grad     : Vector (1 .. Max_Inputs) := [others => 0.0];
      Seams    : Seam_List;
   end record;

   function Failed (R : Result) return Eval;
   --  An Eval with the status and the argument of a plain error.

   function Finish
     (Ev         : Eval;
      Std_Devs   : Vector;
      Correlation : Matrix := No_Correlation) return Propagated;
   --  The standard deviation of the result, after the checks of section 3
   --  of spec/uncertainty.md. Std_Devs has one entry for each input.

   --  Forward-mode derivatives.
   type Dual is record
      V : Long_Float := 0.0;
      G : Vector (1 .. Max_Inputs) := [others => 0.0];
   end record;

   function K (X : Long_Float) return Dual;
   function Var (Index : Positive; X : Long_Float) return Dual;
   function "+" (A, B : Dual) return Dual;
   function "-" (A, B : Dual) return Dual;
   function "*" (A, B : Dual) return Dual;
   function "/" (A, B : Dual) return Dual;
   function Ln (A : Dual) return Dual;
   function Exp (A : Dual) return Dual;
   function Sqrt (A : Dual) return Dual;
   function Sin (A : Dual) return Dual;
   function Cos (A : Dual) return Dual;
   function Pow (A : Dual; P : Long_Float) return Dual;
   function Pow_D (A, E : Dual) return Dual;
   --  A to the power E (both with derivatives); A above 0.
   function Expm1_Over_X (A : Dual) return Dual;
   --  expm1 (x) / x (1 at 0) with its exact derivative; stable near 0.
   function To_Eval (D : Dual; Count : Positive) return Eval;

end Ricemath_Machdesign.Uncertain;
