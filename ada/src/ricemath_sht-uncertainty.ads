with Ricemath_Sht.Generic_Real;

--  The uncertainty of a complex output, and the step from there to amplitude
--  and phase: the port of src/uncertainty.rs. The arithmetic runs in Real.

generic
   type Real is digits <>;
package Ricemath_Sht.Uncertainty with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package G is new Ricemath_Sht.Generic_Real (Real);

   --  The amplitude and the phase of Value with their standard
   --  uncertainties, by the first derivative. With the largest variance
   --  in any direction
   --  largest = (re + im) / 2 + hypot ((re - im) / 2, covariance),
   --  the amplitude is hypot (value.re, value.im), its uncertainty is
   --  sqrt (along), the phase is atan2 (value.im, value.re) in radians from
   --  -pi to pi, and its uncertainty is sqrt (across) / amplitude in
   --  radians. Along and across are the variance of Value along and across
   --  its direction. Variances are in the square of the unit of Value.
   --  Errors: Invalid_Input names value when it is not finite, names
   --  variance when a variance is negative or not finite or when the
   --  covariance is not finite, and names value when its squared amplitude
   --  is not above the largest variance (zero within its uncertainty).
   --  Result is zero on an error.
   procedure Polar
     (Value    : G.Complex;
      Variance : G.Complex_Variance;
      Result   : out G.Polar;
      Status   : out Error);

end Ricemath_Sht.Uncertainty;
