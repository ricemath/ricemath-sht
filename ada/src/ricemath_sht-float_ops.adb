with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Sht.Float_Ops
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Zero : constant Real := 0.0;

   --  Volatile: the compiler must not fold the overflow at compile time.
   pragma
     Warnings
       (Off,
        "*is not modified*",
        Reason => "a volatile read keeps the overflow at run time");
   Largest : Real := Real'Last
   with Volatile;

   function Epsilon return Real is
   begin
      return Real'Epsilon;
   end Epsilon;

   function From_F64 (V : Long_Float) return Real is
   begin
      return Real (V);
   end From_F64;

   function To_F64 (X : Real) return Long_Float is
   begin
      return Long_Float (X);
   end To_F64;

   function Infinity return Real is
      Big : constant Real := Largest;
   begin
      return Big + Big;
   end Infinity;

   function Not_A_Number return Real is
      Inf : constant Real := Infinity;
   begin
      return Inf - Inf;
   end Not_A_Number;

   function Is_Nan (X : Real) return Boolean is
   begin
      return not (X = X);
   end Is_Nan;

   function Is_Finite (X : Real) return Boolean is
   begin
      return X = X and then abs X <= Real'Last;
   end Is_Finite;

   function Round (X : Real) return Real is
   begin
      if not Is_Finite (X) then
         return X;
      end if;
      return Real'Rounding (X);
   end Round;

   function Sqrt (X : Real) return Real is
   begin
      if Is_Nan (X) or else X < Zero then
         return Not_A_Number;
      elsif X = Zero or else X > Real'Last then
         return X;
      end if;
      return Fn.Sqrt (X);
   end Sqrt;

   function Cos (X : Real) return Real is
   begin
      if not Is_Finite (X) then
         return Not_A_Number;
      end if;
      return Fn.Cos (X);
   end Cos;

   function Ln (X : Real) return Real is
   begin
      if Is_Nan (X) or else X < Zero then
         return Not_A_Number;
      elsif X = Zero then
         return -Infinity;
      elsif X > Real'Last then
         return X;
      end if;
      return Fn.Log (X);
   end Ln;

   function Exp (X : Real) return Real is
   begin
      if Is_Nan (X) then
         return X;
      elsif X > Real (709.0) and then Real'Digits > 6 then
         return Infinity;
      elsif X > Real (88.0) and then Real'Digits <= 6 then
         return Infinity;
      elsif X < Real (-745.0) then
         return Zero;
      end if;
      return Fn.Exp (X);
   exception
      when Constraint_Error =>
         return (if X > Zero then Infinity else Zero);
   end Exp;

   procedure Sin_Cos (X : Real; Sin, Cos : out Real) is
   begin
      if not Is_Finite (X) then
         Sin := Not_A_Number;
         Cos := Not_A_Number;
      else
         Sin := Fn.Sin (X);
         Cos := Fn.Cos (X);
      end if;
   end Sin_Cos;

   function Acos (X : Real) return Real is
   begin
      if Is_Nan (X) or else abs X > Real (1.0) then
         return Not_A_Number;
      end if;
      return Fn.Arccos (X);
   end Acos;

   --  Exact product for N up to 20, then the Stirling series of ln (N!).
   function Log_Factorial (N : Natural) return Real is
      Product : Real := 1.0;
   begin
      if N <= 20 then
         for K in 2 .. N loop
            Product := Product * Real (K);
         end loop;
         return Ln (Product);
      end if;
      declare
         X  : constant Real := Real (N) + 1.0;
         X2 : constant Real := X * X;
         T  : constant Real :=
           Real (1.0) / (Real (12.0) * X)
           - Real (1.0) / (Real (360.0) * X * X2)
           + Real (1.0) / (Real (1260.0) * X * X2 * X2);
      begin
         return
           (X - Real (0.5)) * Ln (X) - X + Real (0.9189385332046727) + T;
      end;
   end Log_Factorial;

   function Atan2 (Y, X : Real) return Real is
   begin
      if Is_Nan (Y) or else Is_Nan (X) then
         return Not_A_Number;
      elsif X = Zero and then Y = Zero then
         return Zero;
      end if;
      return Fn.Arctan (Y, X);
   end Atan2;

   function Hypot (X, Y : Real) return Real is
      Ax  : constant Real := abs X;
      Ay  : constant Real := abs Y;
      Big : constant Real := Real'Max (Ax, Ay);
      Rx  : Real;
      Ry  : Real;
   begin
      if Ax > Real'Last or else Ay > Real'Last then
         return Infinity;
      elsif Is_Nan (X) or else Is_Nan (Y) then
         return Not_A_Number;
      elsif Big = Zero then
         return Zero;
      end if;
      Rx := Ax / Big;
      Ry := Ay / Big;
      return Big * Fn.Sqrt (Rx * Rx + Ry * Ry);
   end Hypot;

end Ricemath_Sht.Float_Ops;
