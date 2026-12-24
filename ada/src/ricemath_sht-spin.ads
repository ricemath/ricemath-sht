with Ricemath_Sht.Generic_Real;

--  Spin-weighted spherical harmonics, transforms on the equal-area grid and
--  the rings of that grid: the port of src/spin.rs.
--
--  The spin-weighted function is
--  (-1)^s sqrt ((2l+1)/(4 pi)) d^l_(m,-s) (theta) e^(i m phi).
--  The grid has 4 n_side - 1 rings and 12 n_side^2 pixels of equal area.
--  A map holds the pixels ring by ring from the north. Coefficients of a
--  complex field have order m from -top to top and degree l from |m| to top.
--  Angles are in radians. The computation runs in Long_Float for both types.
--  Each procedure gives its error in Status; an output is unchanged on an
--  error. Arrays are read from their first index.

generic
   type Real is digits <>;
package Ricemath_Sht.Spin with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package G is new Ricemath_Sht.Generic_Real (Real);

   type Real_Array is array (Natural range <>) of Real;
   type Complex_Array is array (Natural range <>) of G.Complex;
   type Variance_Array is array (Natural range <>) of G.Complex_Variance;

   --  The largest degree and the largest n_side.
   Limit : constant := 4096;

   --  The spin-weighted functions of order M for the degrees from
   --  max (|M|, |Spin|); Output (Output'First + I) is degree
   --  max (|M|, |Spin|) + I. Formula: see the Rust doc of spin_column.
   --  Errors: Invalid_Input names spin, m or theta. Length names out when it
   --  is empty. Invalid_Input names out above degree 4096.
   procedure Spin_Column
     (Spin   : Integer;
      M      : Integer;
      Theta  : Real;
      Output : in out Real_Array;
      Status : out Error);

   --  One value of the function of order M and degree Degree, without the
   --  factor e^(i m phi). Errors: Invalid_Input names spin, m, theta, or
   --  degree below max (|M|, |Spin|) or above 4096.
   procedure Spin_Value
     (Spin   : Integer;
      M      : Integer;
      Degree : Natural;
      Theta  : Real;
      Value  : out Real;
      Status : out Error);

   --  The rings of the grid with 12 n_side^2 pixels: for each ring the
   --  cosine of the colatitude, the number of pixels and the first
   --  longitude in radians (3 values for a ring, 3 * (4 n_side - 1) in all).
   --  Errors: Invalid_Input names n_side when it is 0 or above 4096. Length
   --  names out when its length is not 3 * (4 n_side - 1).
   procedure Equal_Area_Rings
     (N_Side : Natural; Output : in out Real_Array; Status : out Error);

   --  The scratch length that the transforms need for degree Top:
   --  5 * Top + 3, cut to Natural'Last. It has no errors.
   function Spin_Scratch_Len (Top : Natural) return Natural;

   --  The number of pixels of the grid: 12 n_side^2.
   --  Errors: Invalid_Input names n_side when it is 0 or above 4096.
   procedure Equal_Area_Pixels
     (N_Side : Natural; Pixels : out Natural; Status : out Error);

   --  The index of degree L and order M in the coefficients of a complex
   --  field of top degree Top; the length of the coefficients is
   --  (Top + 1)^2. Errors: Invalid_Input names top, l or m.
   procedure Spin_Coefficient_Index
     (Top    : Natural;
      L      : Natural;
      M      : Integer;
      Index  : out Natural;
      Status : out Error);

   --  The map of a spin field from its coefficients: each pixel is the sum
   --  over l and m of a_lm * sY_lm. Scratch has at least Spin_Scratch_Len
   --  items. Errors: Invalid_Input names spin, n_side, top or coefficients
   --  (not finite). Length names coefficients (not (top+1)^2), map (not
   --  12 n_side^2) or scratch.
   procedure Spin_Synthesis
     (Spin         : Integer;
      Coefficients : Complex_Array;
      Top          : Natural;
      N_Side       : Natural;
      Map          : in out Complex_Array;
      Scratch      : in out Real_Array;
      Status       : out Error);

   --  The coefficients of a spin field from a map:
   --  a_lm = w * sum over pixels of f * conj (sY_lm), with the equal weight
   --  w = 4 pi / (12 n_side^2). The sum is not an exact quadrature.
   --  Errors: those of Spin_Synthesis, with map for a value that is not
   --  finite.
   procedure Spin_Analysis
     (Spin         : Integer;
      Map          : Complex_Array;
      N_Side       : Natural;
      Top          : Natural;
      Coefficients : in out Complex_Array;
      Scratch      : in out Real_Array;
      Status       : out Error);

   --  The analysis that repeats on the rest, Iterations times. Residual has
   --  the length of the map and Delta the length of the coefficients.
   --  Errors: those of Spin_Analysis, and Length names residual or delta.
   procedure Spin_Analysis_Refined
     (Spin         : Integer;
      Map          : Complex_Array;
      N_Side       : Natural;
      Top          : Natural;
      Iterations   : Natural;
      Coefficients : in out Complex_Array;
      Residual     : in out Complex_Array;
      Delta_Buffer : in out Complex_Array;
      Scratch      : in out Real_Array;
      Status       : out Error);

   --  Spin_Synthesis with the exact variances of the pixels. Std_Dev is one
   --  value for all parts, or the interleaved real and imaginary values of
   --  each coefficient (2 * (top+1)^2 items). Errors: those of
   --  Spin_Synthesis, std_dev (negative, not finite or a wrong length) and
   --  variance (a wrong length).
   procedure Spin_Synthesis_U
     (Spin         : Integer;
      Coefficients : Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      N_Side       : Natural;
      Map          : in out Complex_Array;
      Variance     : in out Variance_Array;
      Scratch      : in out Real_Array;
      Status       : out Error);

   --  Spin_Analysis with the exact variances of the coefficients. Std_Dev is
   --  one value for all parts, or the interleaved values of each pixel
   --  (2 * 12 n_side^2 items). Errors: those of Spin_Analysis, std_dev and
   --  variance as for Spin_Synthesis_U.
   procedure Spin_Analysis_U
     (Spin         : Integer;
      Map          : Complex_Array;
      Std_Dev      : Real_Array;
      N_Side       : Natural;
      Top          : Natural;
      Coefficients : in out Complex_Array;
      Variance     : in out Variance_Array;
      Scratch      : in out Real_Array;
      Status       : out Error);

end Ricemath_Sht.Spin;
