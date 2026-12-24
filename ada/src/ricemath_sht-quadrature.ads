--  Gauss-Legendre quadrature rings: the port of src/quadrature.rs.
--  Angles are in radians. The computation runs in Long_Float for both types.

generic
   type Real is digits <>;
package Ricemath_Sht.Quadrature with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   type Real_Array is array (Natural range <>) of Real;

   --  The cosines of the colatitudes (unitless, from north to south) and
   --  the weights (unitless, their sum is 2) of the Gauss-Legendre rule
   --  with Cosines'Length nodes. It integrates polynomials in the cosine
   --  through degree 2 n - 1. The nodes are the roots of the Legendre
   --  polynomial P_n, found by Newton steps from the start
   --  cos (pi (i + 3/4) / (n + 1/2)); the weight is
   --  2 / ((1 - x^2) P_n'(x)^2).
   --  Errors: Length names cosines when it is empty or has more than 65535
   --  items; Length names weights when its length differs. Both arrays are
   --  unchanged on an error.
   procedure Gauss_Legendre_Rings
     (Cosines : in out Real_Array;
      Weights : in out Real_Array;
      Status  : out Error);

end Ricemath_Sht.Quadrature;
