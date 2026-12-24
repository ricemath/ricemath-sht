--  Orthonormal associated Legendre functions with the Condon-Shortley
--  sign: the port of src/legendre.rs. The recurrence runs in Long_Float
--  for both types.

generic
   type Real is digits <>;
package Ricemath_Sht.Legendre with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   type Real_Array is array (Natural range <>) of Real;

   --  The function of order M and degree M + I is
   --  (-1)^M sqrt ((2 l + 1) / (4 pi) (l - M)! / (l + M)!) P_l^M (Cosine),
   --  where l = M + I. The value is unitless; Cosine is the cosine of the
   --  colatitude. A separate exponent keeps the start value in range; a
   --  value below the range of Long_Float gives 0.
   --  Errors: Length names out when Item is empty. Invalid_Input names
   --  cosine when it is not finite or not in -1 .. 1, names m when it is
   --  above 16384, and names out when it reaches a degree above 16384.
   --  Item is unchanged on an error.
   procedure Column
     (M      : Natural;
      Cosine : Real;
      Item   : in out Real_Array;
      Status : out Error);

   --  The function of order M and degree Degree at X: the last item of
   --  Column with Degree - M + 1 items, with no buffer. It is unitless.
   --  Errors: Invalid_Input names degree when it is below M or above
   --  16384, names x when it is not finite or not in -1 .. 1, and names m
   --  when it is above 16384. Result is 0 on an error.
   procedure Value
     (M      : Natural;
      Degree : Natural;
      X      : Real;
      Result : out Real;
      Status : out Error);

end Ricemath_Sht.Legendre;
