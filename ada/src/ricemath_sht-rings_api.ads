with Ricemath_Sht.Quadrature;

--  Quadrature weights for complete spherical ring grids: the port of
--  src/rings.rs. The computation runs in Long_Float for both types.

generic
   type Real is digits <>;
package Ricemath_Sht.Rings_Api with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package Q is new Ricemath_Sht.Quadrature (Real);

   subtype Real_Array is Q.Real_Array;

   --  The colatitude cosines and the integration weights (both unitless)
   --  of the rings of a sphere grid, from north to south.
   --  The weights integrate polynomials in the cosine through degree n - 1;
   --  their sum is 2. Clenshaw-Curtis uses the angles pi j / (n - 1) in
   --  radians and both poles. Fejer uses pi (j + 1/2) / n. Driscoll-Healy
   --  uses pi j / n and the north pole; its weights are those of the
   --  (n + 1)-node Clenshaw-Curtis rule without the south endpoint.
   --  Gauss-Legendre calls Gauss_Legendre_Rings and integrates through
   --  degree 2 n - 1. The cosine sums take O (n^2) work, no allocation.
   --  Errors: Invalid_Input names rings when the count is outside 1 to
   --  65535, or below 2 for Clenshaw-Curtis. Length names cosines or
   --  weights when its length differs from the count. Both arrays are
   --  unchanged on an error.
   procedure Ring_Weights
     (Ring_Set : Rings;
      Cosines  : in out Real_Array;
      Weights  : in out Real_Array;
      Status   : out Error);

end Ricemath_Sht.Rings_Api;
