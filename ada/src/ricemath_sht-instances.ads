with Ricemath_Sht.Generic_Real;

package Ricemath_Sht.Instances
  with SPARK_Mode => Off  --  Floating-point types.
is

   package Single is new Ricemath_Sht.Generic_Real (Float);

   package Double is new Ricemath_Sht.Generic_Real (Long_Float);

end Ricemath_Sht.Instances;
