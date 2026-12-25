with Ricemath_Sht.Spin;

--  Vector harmonics, gradient, divergence, curl and Laplacian on a sphere:
--  the port of src/vector/mod.rs. A tangent field has a north and an east
--  component on the equal-area grid of Ricemath_Sht.Spin. The gradient part S
--  and the curl part T are scalar potentials with v = grad S + r x grad T.
--  The scalar coefficients of a real field have order m from 0 to l and
--  degree l from m to Top, and (Top + 1) (Top + 2) / 2 items. Radius is a
--  length, in any unit. The computation runs in Long_Float for both types.
--  An output is unchanged on an error. Arrays are read from their first
--  index.

generic
   type Real is digits <>;
package Ricemath_Sht.Vector with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package Sp is new Ricemath_Sht.Spin (Real);

   subtype Value is Real;

   subtype Real_Array is Sp.Real_Array;
   subtype Complex_Array is Sp.Complex_Array;
   subtype Variance_Array is Sp.Variance_Array;

   --  The length of the Work argument: 2 (12 n_side^2 + (Top + 1)^2).
   function Vector_Work_Len (Top, N_Side : Natural) return Natural
   is (2 * (12 * N_Side * N_Side + (Top + 1) * (Top + 1)));

   --  The map of v = grad S + r x grad T from the coefficients of S
   --  (Gradient) and T (Curl). North and East hold 12 n_side^2 values, in
   --  the unit of S divided by Radius. Scratch has at least Spin_Scratch_Len
   --  items.
   --  Errors: Invalid_Input naming top, n_side, radius, gradient or curl
   --  (not finite, or an imaginary part in order 0); Length naming gradient,
   --  curl, north, east, work or scratch.
   procedure Vector_Synthesis
     (Gradient : Complex_Array;
      Curl     : Complex_Array;
      Top      : Natural;
      Radius   : Real;
      N_Side   : Natural;
      North    : in out Real_Array;
      East     : in out Real_Array;
      Work     : in out Complex_Array;
      Scratch  : in out Real_Array;
      Status   : out Error);

   --  As Vector_Synthesis with no curl part.
   procedure Gradient_Field
     (Coefficients : Complex_Array;
      Top          : Natural;
      Radius       : Real;
      N_Side       : Natural;
      North        : in out Real_Array;
      East         : in out Real_Array;
      Work         : in out Complex_Array;
      Scratch      : in out Real_Array;
      Status       : out Error);

   --  The gradient and curl coefficients of a tangent field, with
   --  Iterations refinement steps. Errors: as Vector_Synthesis, and
   --  Invalid_Input naming north when a value is not finite.
   procedure Vector_Analysis
     (North      : Real_Array;
      East       : Real_Array;
      N_Side     : Natural;
      Top        : Natural;
      Radius     : Real;
      Iterations : Natural;
      Gradient   : in out Complex_Array;
      Curl       : in out Complex_Array;
      Work       : in out Complex_Array;
      Scratch    : in out Real_Array;
      Status     : out Error);

   --  The coefficients of the divergence of a tangent field.
   procedure Divergence
     (North      : Real_Array;
      East       : Real_Array;
      N_Side     : Natural;
      Top        : Natural;
      Radius     : Real;
      Iterations : Natural;
      Items      : in out Complex_Array;
      Work       : in out Complex_Array;
      Scratch    : in out Real_Array;
      Status     : out Error);

   --  The coefficients of the vertical component of the curl.
   procedure Vertical_Curl
     (North      : Real_Array;
      East       : Real_Array;
      N_Side     : Natural;
      Top        : Natural;
      Radius     : Real;
      Iterations : Natural;
      Items      : in out Complex_Array;
      Work       : in out Complex_Array;
      Scratch    : in out Real_Array;
      Status     : out Error);

   --  Multiplies each coefficient by -l (l + 1) / Radius^2.
   --  Errors: Invalid_Input naming top, radius or coefficients; Length
   --  naming coefficients.
   procedure Laplacian
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Radius       : Real;
      Status       : out Error);

   --  Multiplies each coefficient by -Radius^2 / (l (l + 1)); degree 0 is
   --  set to zero.
   procedure Inverse_Laplacian
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Radius       : Real;
      Status       : out Error);

   --  Multiplies each coefficient by exp (-l (l + 1) Sigma^2 / (2 Radius^2)).
   --  Sigma is a length. Errors: as Laplacian, and Invalid_Input naming
   --  sigma.
   procedure Gaussian_Smooth
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Radius       : Real;
      Sigma        : Real;
      Status       : out Error);

   --  As Laplacian, with the variances of the result. Std_Dev is one value
   --  for all parts, or the interleaved real and imaginary values of each
   --  coefficient. Errors: as Laplacian, and std_dev (a wrong length, not
   --  finite or negative) and uncertainty (a wrong length).
   procedure Laplacian_U
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Radius       : Real;
      Uncertainty  : in out Variance_Array;
      Status       : out Error);

   procedure Inverse_Laplacian_U
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Radius       : Real;
      Uncertainty  : in out Variance_Array;
      Status       : out Error);

   procedure Gaussian_Smooth_U
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Radius       : Real;
      Sigma        : Real;
      Uncertainty  : in out Variance_Array;
      Status       : out Error);

end Ricemath_Sht.Vector;
