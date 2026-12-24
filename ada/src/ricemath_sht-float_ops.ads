--  The float helpers of the Rust Float trait, for one floating-point type.

generic
   type Real is digits <>;
package Ricemath_Sht.Float_Ops with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   --  The machine epsilon.
   function Epsilon return Real;

   --  The value nearest to V.
   function From_F64 (V : Long_Float) return Real;

   --  The value as Long_Float.
   function To_F64 (X : Real) return Long_Float;

   function Infinity return Real;

   function Not_A_Number return Real;

   function Is_Nan (X : Real) return Boolean;

   --  True when X is neither infinite nor NaN.
   function Is_Finite (X : Real) return Boolean;

   --  The nearest integer, a tie away from 0.
   function Round (X : Real) return Real;

   function Sqrt (X : Real) return Real;

   function Cos (X : Real) return Real;

   --  The natural logarithm.
   function Ln (X : Real) return Real;

   function Exp (X : Real) return Real;

   --  The sine and the cosine of an angle in radians.
   procedure Sin_Cos (X : Real; Sin, Cos : out Real);

   --  The arc cosine in radians; NaN when X is outside -1 .. 1.
   function Acos (X : Real) return Real;

   --  The natural logarithm of N factorial, for N from 0.
   function Log_Factorial (N : Natural) return Real;

   --  The angle of the point (X, Y).
   function Atan2 (Y, X : Real) return Real;

   --  The square root of X * X + Y * Y.
   function Hypot (X, Y : Real) return Real;

end Ricemath_Sht.Float_Ops;
