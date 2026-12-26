with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Machdesign.Uncertain is

   --  Tolerances of the checks; they are not physical values.
   Tol_Corr : constant Long_Float := 1.0e-12;
   Tol_Rel  : constant Long_Float := 1.0e-9;

   function Message (R : Uncertain_Result) return String is
      Arg : constant String := Texts.To_String (R.Argument);
   begin
      case R.Status is
         when Ok => return "";
         when Out_Of_Range => return "argument `" & Arg & "` is outside its range";
         when Not_Finite => return "argument `" & Arg & "` is not finite";
         when Bad_Setting => return "setting `" & Arg & "` is not valid";
         when Bad_Std_Dev =>
            return "std_dev is negative, infinite or NaN";
         when Bad_Correlation =>
            return "correlation matrix " & Texts.To_String (R.Reason);
         when Unavailable =>
            return "unavailable: " & Texts.To_String (R.Reason);
      end case;
   end Message;

   function Failed (R : Result) return Eval is
     (Status => R.Status, Argument => R.Argument, others => <>);

   function Fail (S : Uncertain_Status; Reason : String) return Propagated is
     ((Output => (Status => S, Reason => Texts.To_Bounded_String (Reason),
                  others => <>),
       others => <>));

   function Variance
     (G, U : Vector; R : Matrix) return Long_Float
   is
      S : Long_Float := 0.0;
      N : constant Natural := U'Length;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Rij : constant Long_Float :=
                 (if R'Length (1) = N then R (R'First (1) + I - 1, R'First (2) + J - 1)
                  elsif I = J then 1.0 else 0.0);
            begin
               S := S + G (I) * G (J) * U (U'First + I - 1)
                    * U (U'First + J - 1) * Rij;
            end;
         end loop;
      end loop;
      return Ada.Numerics.Long_Elementary_Functions.Sqrt (Long_Float'Max (S, 0.0));
   end Variance;

   --  Empty text when the matrix is accepted, else the reason.
   function Correlation_Problem (R : Matrix) return String is
      N : constant Natural := R'Length (1);
      L : Matrix (1 .. N, 1 .. N) := [others => [others => 0.0]];
      function E (I, J : Natural) return Long_Float is
        (R (R'First (1) + I - 1, R'First (2) + J - 1));
   begin
      if R'Length (2) /= N then
         return "is not square";
      end if;
      for I in 1 .. N loop
         if abs (E (I, I) - 1.0) > Tol_Corr then
            return "has a diagonal other than 1";
         end if;
         for J in 1 .. N loop
            if not Is_Finite (E (I, J))
              or else abs (E (I, J) - E (Natural (J), Natural (I))) > Tol_Corr
              or else abs (E (I, J)) > 1.0 + Tol_Corr
            then
               return "is not symmetric or has an entry outside -1 to 1";
            end if;
         end loop;
      end loop;
      --  Cholesky test for positive semidefinite (small tolerance).
      for I in 1 .. N loop
         for J in 1 .. I loop
            declare
               S : Long_Float := E (I, J);
            begin
               for P in 1 .. J - 1 loop
                  S := S - L (I, P) * L (J, P);
               end loop;
               if I = J then
                  if S < -Tol_Rel then
                     return "is not positive semidefinite";
                  end if;
                  L (I, I) := Ada.Numerics.Long_Elementary_Functions.Sqrt
                    (Long_Float'Max (S, 0.0));
               elsif L (J, J) > Tol_Rel then
                  L (I, J) := S / L (J, J);
               elsif abs S > Tol_Rel then
                  return "is not positive semidefinite";
               end if;
            end;
         end loop;
      end loop;
      return "";
   end Correlation_Problem;

   function Finish
     (Ev : Eval; Std_Devs : Vector; Correlation : Matrix := No_Correlation)
      return Propagated
   is
      N : constant Natural := Ev.Count;
      Out_P : Propagated;
   begin
      if Ev.Status /= Ok then
         return (Output => (Status => Uncertain_Status'Val (Status_Kind'Pos (Ev.Status)),
                            Argument => Texts.To_Bounded_String
                              (Names.To_String (Ev.Argument)),
                            others => <>),
                 others => <>);
      end if;
      if Std_Devs'Length /= N then
         return (Output => (Status => Out_Of_Range,
                            Argument => Texts.To_Bounded_String ("std_devs"),
                            others => <>),
                 others => <>);
      end if;
      for S of Std_Devs loop
         if not (Is_Finite (S) and then S >= 0.0) then
            return Fail (Bad_Std_Dev, "");
         end if;
      end loop;
      if Correlation'Length (1) > 0 then
         if Correlation'Length (1) /= N then
            return Fail (Bad_Correlation, "has the wrong size");
         end if;
         declare
            Why : constant String := Correlation_Problem (Correlation);
         begin
            if Why /= "" then
               return Fail (Bad_Correlation, Why);
            end if;
         end;
      end if;
      if Ev.No_Failure then
         return Fail (Unavailable, "no failure expected");
      elsif Ev.No_Load then
         return Fail (Unavailable, "no load");
      elsif not Is_Finite (Ev.Value) then
         return (Output => (Status => Not_Finite,
                            Argument => Texts.To_Bounded_String ("result"),
                            others => <>),
                 others => <>);
      end if;
      for I in 1 .. N loop
         if not Is_Finite (Ev.Grad (I)) then
            return Fail (Unavailable,
                         "the derivative is not finite at this point");
         end if;
      end loop;
      Out_P.Count := N;
      Out_P.Gradient := Ev.Grad;
      Out_P.Output.Value := Ev.Value;
      Out_P.Output.Std_Dev := Variance (Ev.Grad (1 .. N), Std_Devs, Correlation);
      for S of Ev.Seams loop
         if S.Active and then Is_Finite (S.G)
           and then abs S.G <= 2.0 * Variance (S.Grad (1 .. N), Std_Devs, Correlation)
         then
            Out_P.Output.Warning := Near_Limit;
            Out_P.Output.Warning_Input := S.Name;
         end if;
      end loop;
      return Out_P;
   end Finish;

   function K (X : Long_Float) return Dual is ((V => X, G => [others => 0.0]));

   function Var (Index : Positive; X : Long_Float) return Dual is
      D : Dual := (V => X, G => [others => 0.0]);
   begin
      D.G (Index) := 1.0;
      return D;
   end Var;

   function "+" (A, B : Dual) return Dual is
      R : Dual;
   begin
      R.V := A.V + B.V;
      for I in R.G'Range loop
         R.G (I) := A.G (I) + B.G (I);
      end loop;
      return R;
   end "+";

   function "-" (A, B : Dual) return Dual is
      R : Dual;
   begin
      R.V := A.V - B.V;
      for I in R.G'Range loop
         R.G (I) := A.G (I) - B.G (I);
      end loop;
      return R;
   end "-";

   function "*" (A, B : Dual) return Dual is
      R : Dual;
   begin
      R.V := A.V * B.V;
      for I in R.G'Range loop
         R.G (I) := A.G (I) * B.V + A.V * B.G (I);
      end loop;
      return R;
   end "*";

   function "/" (A, B : Dual) return Dual is
      R : Dual;
   begin
      R.V := A.V / B.V;
      for I in R.G'Range loop
         R.G (I) := (A.G (I) * B.V - A.V * B.G (I)) / (B.V * B.V);
      end loop;
      return R;
   end "/";

   package Fn renames Ada.Numerics.Long_Elementary_Functions;
   function "**" (X, Y : Long_Float) return Long_Float renames Fn."**";

   function Chain (A : Dual; Value, Slope : Long_Float) return Dual is
      R : Dual;
   begin
      R.V := Value;
      for I in R.G'Range loop
         R.G (I) := Slope * A.G (I);
      end loop;
      return R;
   end Chain;

   function Ln (A : Dual) return Dual is (Chain (A, Fn.Log (A.V), 1.0 / A.V));

   function Exp (A : Dual) return Dual is
      E : constant Long_Float := Fn.Exp (A.V);
   begin
      return Chain (A, E, E);
   end Exp;

   function Sqrt (A : Dual) return Dual is
      R : constant Long_Float := Fn.Sqrt (A.V);
   begin
      return Chain (A, R, 0.5 / R);
   end Sqrt;

   function Sin (A : Dual) return Dual is
     (Chain (A, Fn.Sin (A.V), Fn.Cos (A.V)));

   function Cos (A : Dual) return Dual is
     (Chain (A, Fn.Cos (A.V), -Fn.Sin (A.V)));

   function Pow (A : Dual; P : Long_Float) return Dual is
     (Chain (A, A.V ** P, P * A.V ** (P - 1.0)));

   function Pow_D (A, E : Dual) return Dual is
      Value : constant Long_Float := A.V ** E.V;
      Dv    : constant Long_Float := E.V * A.V ** (E.V - 1.0);
      De    : constant Long_Float := Value * Fn.Log (A.V);
      R     : Dual;
   begin
      R.V := Value;
      for I in R.G'Range loop
         R.G (I) := Dv * A.G (I) + De * E.G (I);
      end loop;
      return R;
   end Pow_D;

   function Expm1_Over_X (A : Dual) return Dual is
      X : constant Long_Float := A.V;
      G, Dg, Term : Long_Float;
      Coef : constant Vector (1 .. 7) :=
        [1.0 / 2.0, 1.0 / 3.0, 1.0 / 8.0, 1.0 / 30.0, 1.0 / 144.0,
         1.0 / 840.0, 1.0 / 5760.0];
   begin
      if X = 0.0 then
         return Chain (A, 1.0, 0.5);
      end if;
      if abs X < 0.5 then
         --  The series sum x^k / (k + 1)!, which has no cancellation.
         G := 0.0;
         Term := 1.0;
         for K in 1 .. 30 loop
            G := G + Term;
            Term := Term * X / Long_Float (K + 1);
         end loop;
      else
         G := (Fn.Exp (X) - 1.0) / X;
      end if;
      if abs X < 0.05 then
         Dg := 0.0;
         for I in reverse Coef'Range loop
            Dg := Dg * X + Coef (I);
         end loop;
      else
         Dg := (Fn.Exp (X) * (X - 1.0) + 1.0) / (X * X);
      end if;
      return Chain (A, G, Dg);
   end Expm1_Over_X;

   function To_Eval (D : Dual; Count : Positive) return Eval is
     (Count => Count, Value => D.V, Grad => D.G, others => <>);

end Ricemath_Machdesign.Uncertain;
