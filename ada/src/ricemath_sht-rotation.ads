with Ricemath_Sht.Generic_Real;

--  Wigner rotations and power of real-map coefficients: the port of
--  src/rotation.rs. The arithmetic runs in Long_Float for both types.
--  Errors of stored real and imaginary parts are independent. Negative
--  orders follow real-map conjugate symmetry; they are not independent
--  samples. Coefficients of order m from 0 to top and degree l from m to top
--  are stored by order: the index of (l, m) is
--  m * (2 top + 3 - m) / 2 + l - m, counted from the first index of the
--  array. Angles are in radians. An output is unchanged on an error.

generic
   type Real is digits <>;
package Ricemath_Sht.Rotation with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package G is new Ricemath_Sht.Generic_Real (Real);

   type Real_Array is array (Natural range <>) of Real;
   type Complex_Array is array (Natural range <>) of G.Complex;
   type Variance_Array is array (Natural range <>) of G.Complex_Variance;

   --  The table d^l_ab (beta) of the middle factor of the Wigner D-matrix,
   --  in row order, with both orders a and b from -l to l; it is unitless.
   --  A scaled three-term recurrence runs inward from both endpoints and
   --  joins near b = a cos (beta). Each row has unit norm. Work and output
   --  size are O (l^2).
   --  Errors: Invalid_Input names l above 1024, and names beta when it is
   --  not finite. Length names out when its length is not (2 l + 1)^2.
   procedure Wigner_D
     (L      : Natural;
      Beta   : Real;
      Output : in out Real_Array;
      Status : out Error);

   --  Rotates the coefficients in place with
   --  D_ab = exp (-i a alpha) d_ab exp (-i b gamma). Each degree uses only
   --  its own input coefficients. Scratch needs at least
   --  (2 top + 1)^2 + 2 (top + 1) entries. Work is O (top^3).
   --  Errors: Invalid_Input names top above 16384 or above 1024, names
   --  coefficients when a part is not finite or an order-zero entry is not
   --  real, and names alpha, beta or gamma when it is not finite. Length
   --  names coefficients when its length is not (top + 1) (top + 2) / 2, and
   --  names scratch when it is too short.
   procedure Rotate
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Alpha        : Real;
      Beta         : Real;
      Gamma        : Real;
      Scratch      : in out Real_Array;
      Status       : out Error);

   --  Rotates like Rotate and writes the variance and the covariance of each
   --  rotated coefficient, in the square of the unit of the coefficient.
   --  Std_Dev has one value or interleaved real and imaginary values for all
   --  coefficients. Imaginary order-zero deviations have no effect.
   --  Errors: those of Rotate; then Length names std_dev when its length is
   --  not 1 and not twice the number of coefficients, Invalid_Input names
   --  std_dev when a value is not finite or is negative, and Length names
   --  uncertainty when its length is not the number of coefficients.
   procedure Rotate_U
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Alpha        : Real;
      Beta         : Real;
      Gamma        : Real;
      Uncertainty  : in out Variance_Array;
      Scratch      : in out Real_Array;
      Status       : out Error);

   --  The mean squared coefficient of each degree:
   --  C_l = (|a_l0|^2 + 2 sum_(m>0) |a_lm|^2) / (2 l + 1), in the square of
   --  the unit of the coefficients.
   --  Errors: Invalid_Input names top above 16384, and names coefficients
   --  when a part is not finite or an order-zero entry is not real. Length
   --  names coefficients and names out when its length is not top + 1.
   procedure Power_Spectrum
     (Coefficients : Complex_Array;
      Top          : Natural;
      Output       : in out Real_Array;
      Status       : out Error);

   --  The power of Power_Spectrum, its first-derivative standard
   --  uncertainty and the additive noise bias, in the square of the unit of
   --  the coefficients. The bias is exact for zero-mean noise.
   --  Errors: those of Power_Spectrum, and for Std_Dev those of Rotate_U;
   --  Length names uncertainty and noise_bias when its length is not
   --  top + 1.
   procedure Power_Spectrum_U
     (Coefficients : Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Output       : in out Real_Array;
      Uncertainty  : in out Real_Array;
      Noise_Bias   : in out Real_Array;
      Status       : out Error);

end Ricemath_Sht.Rotation;
