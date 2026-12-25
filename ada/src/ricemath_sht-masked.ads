--  The power spectrum of a scalar field on a cut sky: the Ada port of
--  src/masked/mod.rs. The computation runs in Long_Float for both types;
--  the result is rounded to Real.

generic
   type Real is digits <>;
package Ricemath_Sht.Masked with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   type Real_Array is array (Natural range <>) of Real;

   type Work_Array is array (Natural range <>) of Long_Float;

   type Edge_Array is array (Natural range <>) of Natural;

   --  The coupling matrix of a mask for the degrees 0 .. Top. W (W'First + l)
   --  is the power spectrum of the mask; a degree beyond W'Length counts as
   --  0. Items holds (Top + 1)^2 values, row by row. A mask equal to 1 gives
   --  the unit matrix.
   --  Errors: Invalid_Input naming top (above 1023) or w (empty, not finite
   --  or negative); Length naming out.
   procedure Mask_Coupling
     (W      : Real_Array;
      Top    : Natural;
      Items  : in out Real_Array;
      Status : out Error);

   --  The mean of the matrix M ((Top + 1)^2 values) over each pair of bins.
   --  Edges rise strictly; bin b holds the degrees Edges (b) .. Edges (b+1)-1.
   --  Items holds (bins)^2 values.
   --  Errors: Invalid_Input naming top or edges; Length naming m or out.
   procedure Bin_Matrix
     (M      : Real_Array;
      Top    : Natural;
      Edges  : Edge_Array;
      Items  : in out Real_Array;
      Status : out Error);

   --  The mean of the spectrum C over each bin.
   --  Errors: Invalid_Input naming edges; Length naming out.
   procedure Bin_Spectrum
     (C      : Real_Array;
      Edges  : Edge_Array;
      Items  : in out Real_Array;
      Status : out Error);

   --  The length of the Work argument of Decouple: 2 N^2.
   function Decouple_Work_Len (N : Natural) return Natural
   is (2 * N * N);

   --  Solves K x = C for the N bins (K is N x N, row by row).
   --  Errors: Invalid_Input naming n, k (not finite, or not solvable);
   --  Length naming k, c, work or out.
   procedure Decouple
     (K      : Real_Array;
      N      : Natural;
      C      : Real_Array;
      Work   : in out Work_Array;
      Items  : in out Real_Array;
      Status : out Error);

   --  As Decouple, with the uncertainty of each result for the standard
   --  deviations Std_Dev of C.
   --  Errors: as Decouple; Invalid_Input naming std_dev; Length naming
   --  std_dev or uncertainty.
   procedure Decouple_U
     (K           : Real_Array;
      N           : Natural;
      C           : Real_Array;
      Std_Dev     : Real_Array;
      Work        : in out Work_Array;
      Items       : in out Real_Array;
      Uncertainty : in out Real_Array;
      Status      : out Error);

   --  The value at colatitude Theta (radians) of the cap mask: 1 up to
   --  Radius - Width, 0 from Radius, a raised cosine between.
   --  Errors: Invalid_Input naming theta, radius or width. Result is 0 on an
   --  error.
   procedure Apodised_Cap
     (Theta, Radius, Width : Real; Result : out Real; Status : out Error);

   --  The length of the Work argument of Apodised_Cap_Spectrum.
   function Apodised_Cap_Work_Len (Top : Natural) return Natural
   is (2 * (2 * Top + 32) + 2 * (Top + 1));

   --  The power spectrum W (0 .. Top) of the cap mask.
   --  Errors: Invalid_Input naming top (above 2046), radius or width;
   --  Length naming out or work.
   procedure Apodised_Cap_Spectrum
     (Radius, Width : Real;
      Top           : Natural;
      Work          : Work_Array;
      Items         : in out Real_Array;
      Status        : out Error);

end Ricemath_Sht.Masked;
