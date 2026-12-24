with Ricemath_Sht.Float_Ops;

package body Ricemath_Sht.Uncertainty
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package R is new Ricemath_Sht.Float_Ops (Real);

   --  The square root of V when V is above 0, else 0.
   function Root (V : Real) return Real
   is (if V > 0.0 then R.Sqrt (V) else 0.0);

   procedure Polar
     (Value    : G.Complex;
      Variance : G.Complex_Variance;
      Result   : out G.Polar;
      Status   : out Error) is
   begin
      Result := (others => 0.0);
      Status := (Kind => Ok);
      if not (R.Is_Finite (Value.Re) and then R.Is_Finite (Value.Im)) then
         Status := Invalid_Input_Error ("value", "must be finite");
         return;
      end if;
      if not (R.Is_Finite (Variance.Re)
              and then Variance.Re >= 0.0
              and then R.Is_Finite (Variance.Im)
              and then Variance.Im >= 0.0
              and then R.Is_Finite (Variance.Covariance))
      then
         Status :=
           Invalid_Input_Error
             ("variance", "must be finite and not negative");
         return;
      end if;
      declare
         Re        : constant Real := Variance.Re;
         Im        : constant Real := Variance.Im;
         Cov       : constant Real := Variance.Covariance;
         Largest   : constant Real :=
           (Re + Im) * 0.5 + R.Hypot ((Re - Im) * 0.5, Cov);
         Amplitude : constant Real := R.Hypot (Value.Re, Value.Im);
      begin
         if Amplitude * Amplitude <= Largest then
            Status :=
              Invalid_Input_Error ("value", "is zero within its uncertainty");
            return;
         end if;
         declare
            Cos    : constant Real := Value.Re / Amplitude;
            Sin    : constant Real := Value.Im / Amplitude;
            Cross  : constant Real := Cos * Sin * Cov * 2.0;
            Along  : constant Real := Cos * Cos * Re + Sin * Sin * Im + Cross;
            Across : constant Real := Sin * Sin * Re + Cos * Cos * Im - Cross;
         begin
            Result :=
              (Amplitude         => Amplitude,
               Amplitude_Std_Dev => Root (Along),
               Phase             => R.Atan2 (Value.Im, Value.Re),
               Phase_Std_Dev     => Root (Across) / Amplitude);
         end;
      end;
   end Polar;

end Ricemath_Sht.Uncertainty;
