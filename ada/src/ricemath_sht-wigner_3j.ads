--  Wigner 3j symbols, Clebsch-Gordan coefficients and Gaunt coefficients:
--  the port of src/wigner3j/mod.rs. The computation runs in Long_Float for
--  both types; the result is rounded to Real.

generic
   type Real is digits <>;
package Ricemath_Sht.Wigner_3J with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   type Real_Array is array (Natural range <>) of Real;

   --  The symbol (j1 j2 j3; m1 m2 m3), unitless. A forbidden combination
   --  gives 0. Limits: J1 and J2 at most 1023, J3 at most 2046, and
   --  abs M <= J for each column.
   --  Errors: Invalid_Input naming j1, j2, j3, m1, m2 or m3.
   procedure Wigner_3J
     (J1, J2, J3 : Natural;
      M1, M2, M3 : Integer;
      Value      : out Real;
      Status     : out Error);

   --  The smallest j3 and the count of the family with j1, j2, m1 and m2
   --  fixed. Errors: Invalid_Input naming j1, j2, m1 or m2.
   procedure Wigner_3J_Range
     (J1, J2 : Natural;
      M1, M2 : Integer;
      J3_Min : out Natural;
      Count  : out Natural;
      Status : out Error);

   --  Items (Items'First + i) is (j1 j2 j3; m1 m2 -m1-m2) for
   --  j3 = J3_Min + i. Items'Length must equal the count of
   --  Wigner_3J_Range. Errors: as Wigner_3J_Range; Length naming out.
   procedure Wigner_3J_All
     (J1, J2 : Natural;
      M1, M2 : Integer;
      Items  : in out Real_Array;
      J3_Min : out Natural;
      Status : out Error);

   --  (-1)^(j1-j2+m) sqrt(2j+1) (j1 j2 j; m1 m2 -m).
   --  Errors: Invalid_Input naming j1, j2, j, m1, m2 or m.
   procedure Clebsch_Gordan
     (J1     : Natural;
      M1     : Integer;
      J2     : Natural;
      M2     : Integer;
      J      : Natural;
      M      : Integer;
      Value  : out Real;
      Status : out Error);

   --  The integral of Y1 Y2 Y3 over the sphere (no conjugate). An odd
   --  l1 + l2 + l3 gives 0.
   --  Errors: Invalid_Input naming l1, l2, l3, m1, m2 or m3.
   procedure Gaunt
     (L1, L2, L3 : Natural;
      M1, M2, M3 : Integer;
      Value      : out Real;
      Status     : out Error);

end Ricemath_Sht.Wigner_3J;
