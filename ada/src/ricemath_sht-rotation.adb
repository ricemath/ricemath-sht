with Ricemath_Sht.Float_Ops;

package body Ricemath_Sht.Rotation
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package D is new Ricemath_Sht.Float_Ops (Long_Float);
   package R is new Ricemath_Sht.Float_Ops (Real);

   type Pair is record
      Re : Long_Float := 0.0;
      Im : Long_Float := 0.0;
   end record;

   Tau : constant Long_Float := 6.283_185_307_179_586;

   function Num (I : Natural) return Long_Float
   is (Long_Float (I));

   function At_Item (A : Real_Array; I : Natural) return Long_Float
   is (if I <= A'Length - 1 and then A'Length > 0
       then Long_Float (A (A'First + I))
       else 0.0);

   procedure Put (A : in out Real_Array; I : Natural; V : Long_Float) is
   begin
      if A'Length > 0 and then I <= A'Length - 1 then
         A (A'First + I) := Real (V);
      end if;
   end Put;

   --  The position of (l, m) counted from 0.
   function Index (Top, L, M : Natural) return Natural
   is (M * (2 * Top + 3 - M) / 2 + L - M);

   --  The remainder of X by Y with the sign of X.
   function Fmod (X, Y : Long_Float) return Long_Float is
      Result : Long_Float := Long_Float'Remainder (X, Y);
   begin
      if X >= 0.0 and then Result < 0.0 then
         Result := Result + Y;
      elsif X < 0.0 and then Result > 0.0 then
         Result := Result - Y;
      end if;
      return Result;
   end Fmod;

   function Invalid (Name, Reason : String) return Error
   is (Invalid_Input_Error (Name, Reason));

   procedure Check_Length
     (Name : String; Found, Expected : Natural; Status : in out Error) is
   begin
      if Status.Kind = Ok and then Found /= Expected then
         Status := Length_Error (Name, Expected, Found);
      end if;
   end Check_Length;

   procedure Check_Degree
     (L : Natural; Name : String; Limit : Natural; Status : in out Error) is
   begin
      if Status.Kind = Ok and then L > Limit then
         Status := Invalid (Name, "exceeds supported degree");
      end if;
   end Check_Degree;

   procedure Coefficients_Valid
     (A : Complex_Array; Top : Natural; Status : in out Error) is
   begin
      Check_Degree (Top, "top", Max_Degree, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Check_Length
        ("coefficients", A'Length, (Top + 1) * (Top + 2) / 2, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for I in A'Range loop
         if not (R.Is_Finite (A (I).Re) and then R.Is_Finite (A (I).Im))
           or else (I - A'First <= Top and then A (I).Im /= 0.0)
         then
            Status :=
              Invalid
                ("coefficients",
                 "must be finite with real order-zero entries");
            return;
         end if;
      end loop;
   end Coefficients_Valid;

   procedure Deviations
     (S : Real_Array; Count : Natural; Status : in out Error) is
   begin
      if S'Length /= 1 then
         Check_Length ("std_dev", S'Length, 2 * Count, Status);
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for V of S loop
         if not R.Is_Finite (V) or else V < 0.0 then
            Status := Invalid ("std_dev", "must be finite and nonnegative");
            return;
         end if;
      end loop;
   end Deviations;

   function Deviation (S : Real_Array; I : Natural) return Long_Float
   is (At_Item (S, (if S'Length = 1 then 0 else I)));

   --  The kernel for the half-angle identities that avoid cancellation at
   --  beta close to 0 or pi.
   function Diagonal (A, B, S, C : Long_Float) return Long_Float
   is (if C >= 0.0
       then (A - B) + B * S * S / (1.0 + C)
       else (A + B) - B * S * S / (1.0 - C));

   --  The step of the recurrence for the entry B + 1 from the left.
   function Left_Next
     (N, B : Natural; A, S, C : Long_Float; Row : Real_Array) return Long_Float
   is
      Prev : constant Long_Float :=
        (if B = 0 then 0.0 else At_Item (Row, B - 1));
      Lm   : constant Long_Float := Num (B) - Num ((N - 1) / 2);
   begin
      return
        ((-2.0)
         * Diagonal (A, Lm, S, C)
         / S
         * At_Item (Row, B)
         - D.Sqrt (Num (B) * Num (N - B)) * Prev)
        / D.Sqrt (Num (B + 1) * Num (N - 1 - B));
   end Left_Next;

   --  The step of the recurrence for the entry B - 1 from the right.
   function Right_Next
     (N, B : Natural; A, S, C : Long_Float; Row : Real_Array) return Long_Float
   is
      Following : constant Long_Float :=
        (if B + 1 = N then 0.0 else At_Item (Row, B + 1));
      Lm        : constant Long_Float := Num (B) - Num ((N - 1) / 2);
   begin
      return
        ((-2.0)
         * Diagonal (A, Lm, S, C)
         / S
         * At_Item (Row, B)
         - D.Sqrt (Num (B + 1) * Num (N - 1 - B)) * Following)
        / D.Sqrt (Num (B) * Num (N - B));
   end Right_Next;

   --  Divides the entries First .. Last by Divisor.
   procedure Scale_Down
     (Row : in out Real_Array; First, Last : Natural; Divisor : Long_Float) is
   begin
      for I in First .. Last loop
         Put (Row, I, At_Item (Row, I) / Divisor);
      end loop;
   end Scale_Down;

   procedure Left_Sweep
     (N, Split : Natural; A, S, C : Long_Float; Row : in out Real_Array)
   is
      Active_Start : Natural := 0;
   begin
      for B in 0 .. Split loop
         declare
            Next : constant Long_Float := Left_Next (N, B, A, S, C, Row);
         begin
            if abs Next > 1.0e10 then
               Scale_Down (Row, Active_Start, B + 1, abs Next);
               Put (Row, B + 1, Next / abs Next);
            else
               Put (Row, B + 1, Next);
            end if;
         end;
         while Active_Start < B
           and then abs At_Item (Row, Active_Start) < 1.0e-30
         loop
            Put (Row, Active_Start, 0.0);
            Active_Start := Active_Start + 1;
         end loop;
      end loop;
   end Left_Sweep;

   procedure Right_Sweep
     (N, Split : Natural; A, S, C : Long_Float; Row : in out Real_Array)
   is
      Active_End : Natural := N;
   begin
      Put (Row, N - 1, 1.0);
      for B in reverse Split + 1 .. N - 1 loop
         declare
            Prev : constant Long_Float := Right_Next (N, B, A, S, C, Row);
         begin
            if abs Prev > 1.0e10 then
               Scale_Down (Row, B - 1, Active_End - 1, abs Prev);
               Put (Row, B - 1, Prev / abs Prev);
            else
               Put (Row, B - 1, Prev);
            end if;
         end;
         while Active_End > B + 1
           and then abs At_Item (Row, Active_End - 1) < 1.0e-30
         loop
            Active_End := Active_End - 1;
            Put (Row, Active_End, 0.0);
         end loop;
      end loop;
   end Right_Sweep;

   --  One row R of the table of degree L, for sin and cos of beta.
   procedure Wigner_Row
     (L, Row_Index : Natural; S, C : Long_Float; Row : in out Real_Array)
   is
      N      : constant Natural := 2 * L + 1;
      A      : constant Long_Float := Num (Row_Index) - Num (L);
      Target : constant Long_Float := A * C + Num (L);
      Split  : Natural := 0;
   begin
      --  The join is chosen by comparison, with no float-to-integer step.
      while Split < N - 1 and then Num (Split) + 0.5 < Target loop
         Split := Split + 1;
      end loop;
      Split := Natural'Min (Split, N - 2);
      Put
        (Row, 0, (if S > 0.0 and then Row_Index mod 2 = 1 then -1.0 else 1.0));
      Left_Sweep (N, Split, A, S, C, Row);
      declare
         Left_0                             : constant Long_Float :=
           At_Item (Row, Split);
         Left_1                             : constant Long_Float :=
           At_Item (Row, Split + 1);
         Right_0, Right_1, Ratio, Sum, Norm : Long_Float;
      begin
         Right_Sweep (N, Split, A, S, C, Row);
         Right_0 := At_Item (Row, Split);
         Right_1 := At_Item (Row, Split + 1);
         Ratio :=
           (Left_0 * Right_0 + Left_1 * Right_1)
           / (Right_0 * Right_0 + Right_1 * Right_1);
         for I in Split .. N - 1 loop
            Put (Row, I, At_Item (Row, I) * Ratio);
         end loop;
         Sum := 0.0;
         for I in 0 .. N - 1 loop
            Sum := Sum + At_Item (Row, I) * At_Item (Row, I);
         end loop;
         Norm := D.Sqrt (Sum);
         Scale_Down (Row, 0, N - 1, Norm);
      end;
   end Wigner_Row;

   --  The table for a beta with sin S and cos C, when the sweeps are not
   --  needed: degree 0, or beta at 0 or pi.
   procedure Wigner_Endpoint
     (L : Natural; C : Long_Float; Output : in out Real_Array)
   is
      N : constant Natural := 2 * L + 1;
   begin
      Output := [others => 0.0];
      for Row_Index in 0 .. N - 1 loop
         Put
           (Output,
            Row_Index
            * N
            + (if C >= 0.0 then Row_Index else N - 1 - Row_Index),
            (if C < 0.0 and then (L + Row_Index) mod 2 = 1
             then -1.0
             else 1.0));
      end loop;
   end Wigner_Endpoint;

   procedure Wigner_D
     (L : Natural; Beta : Real; Output : in out Real_Array; Status : out Error)
   is
      N    : Natural;
      S, C : Long_Float;
   begin
      Status := (Kind => Ok);
      Check_Degree (L, "l", 1024, Status);
      if Status.Kind = Ok and then not R.Is_Finite (Beta) then
         Status := Invalid ("beta", "must be finite");
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      N := 2 * L + 1;
      Check_Length ("out", Output'Length, N * N, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      D.Sin_Cos (Long_Float (Beta), S, C);
      if L = 0 or else abs S < 1.0e-150 then
         Wigner_Endpoint (L, C, Output);
         return;
      end if;
      for Row_Index in 0 .. N - 1 loop
         Wigner_Row
           (L,
            Row_Index,
            S,
            C,
            Output
              (Output'First
               + Row_Index * N
               .. Output'First + Row_Index * N + N - 1));
      end loop;
   end Wigner_D;

   --  The phase exp (-i angle).
   function Phase (Angle : Long_Float) return Pair is
      S, C : Long_Float;
   begin
      D.Sin_Cos (Angle, S, C);
      return (Re => C, Im => -S);
   end Phase;

   --  The kernels for the independent real and imaginary part of a stored
   --  coefficient of order K, for the output of order M of degree L.
   procedure Kernels
     (Table                    : Real_Array;
      L, M, K                  : Natural;
      Alpha, Gamma             : Real;
      Real_Kernel, Imag_Kernel : out Pair)
   is
      N        : constant Natural := 2 * L + 1;
      Angle_A  : constant Long_Float :=
        Num (M) * Fmod (Long_Float (Alpha), Tau);
      Angle_G  : constant Long_Float :=
        Num (K) * Fmod (Long_Float (Gamma), Tau);
      P        : constant Pair := Phase (Angle_A + Angle_G);
      Positive : constant Long_Float := At_Item (Table, (L + M) * N + L + K);
   begin
      Real_Kernel := (P.Re * Positive, P.Im * Positive);
      Imag_Kernel := (0.0, 0.0);
      if K = 0 then
         return;
      end if;
      declare
         Q        : constant Pair := Phase (Angle_A - Angle_G);
         Negative : constant Long_Float :=
           At_Item (Table, (L + M) * N + L - K)
           * (if K mod 2 = 0 then 1.0 else -1.0);
         Neg      : constant Pair := (Q.Re * Negative, Q.Im * Negative);
         Diff     : constant Pair :=
           (Real_Kernel.Re - Neg.Re, Real_Kernel.Im - Neg.Im);
      begin
         Real_Kernel := (Real_Kernel.Re + Neg.Re, Real_Kernel.Im + Neg.Im);
         Imag_Kernel := (-Diff.Im, Diff.Re);
      end;
   end Kernels;

   procedure Rotation_Valid
     (A       : Complex_Array;
      Top     : Natural;
      Angles  : Real_Array;
      Scratch : Real_Array;
      Status  : out Error)
   is
      Names    : constant array (0 .. 2) of Text :=
        [To_Text ("alpha"), To_Text ("beta"), To_Text ("gamma")];
      Expected : Natural;
   begin
      Status := (Kind => Ok);
      Coefficients_Valid (A, Top, Status);
      Check_Degree (Top, "top", 1024, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for I in Angles'Range loop
         if not R.Is_Finite (Angles (I)) then
            Status :=
              Invalid (Image (Names (I - Angles'First)), "must be finite");
            return;
         end if;
      end loop;
      Expected := (2 * Top + 1)**2 + 2 * (Top + 1);
      if Scratch'Length < Expected then
         Status := Length_Error ("scratch", Expected, Scratch'Length);
      end if;
   end Rotation_Valid;

   procedure Rotate
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Alpha        : Real;
      Beta         : Real;
      Gamma        : Real;
      Scratch      : in out Real_Array;
      Status       : out Error) is
   begin
      Rotation_Valid
        (Coefficients, Top, [Alpha, Beta, Gamma], Scratch, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for L in 0 .. Top loop
         declare
            N      : constant Natural := (2 * L + 1)**2;
            Table  : Real_Array renames
              Scratch (Scratch'First .. Scratch'First + N - 1);
            Values : Real_Array renames
              Scratch (Scratch'First + N .. Scratch'Last);
            Kr, Ki : Pair;
            Sum    : Pair;
            Step   : Error;
         begin
            Wigner_D (L, Beta, Table, Step);
            Status := Step;
            if Status.Kind /= Ok then
               return;
            end if;
            for K in 0 .. L loop
               declare
                  V : constant G.Complex :=
                    Coefficients (Coefficients'First + Index (Top, L, K));
               begin
                  Put (Values, 2 * K, Long_Float (V.Re));
                  Put (Values, 2 * K + 1, Long_Float (V.Im));
               end;
            end loop;
            for M in 0 .. L loop
               Sum := (0.0, 0.0);
               for K in 0 .. L loop
                  Kernels (Table, L, M, K, Alpha, Gamma, Kr, Ki);
                  Sum.Re :=
                    Sum.Re
                    + (Kr.Re
                       * At_Item (Values, 2 * K)
                       + Ki.Re * At_Item (Values, 2 * K + 1));
                  Sum.Im :=
                    Sum.Im
                    + (Kr.Im
                       * At_Item (Values, 2 * K)
                       + Ki.Im * At_Item (Values, 2 * K + 1));
               end loop;
               Coefficients (Coefficients'First + Index (Top, L, M)) :=
                 (Re => Real (Sum.Re),
                  Im => (if M = 0 then 0.0 else Real (Sum.Im)));
            end loop;
         end;
      end loop;
   end Rotate;

   --  The variances of one rotated coefficient of order M, degree L.
   function Variance_Of
     (Table        : Real_Array;
      Std_Dev      : Real_Array;
      Top, L, M    : Natural;
      Alpha, Gamma : Real) return G.Complex_Variance
   is
      Vr, Vi, Cov : Long_Float := 0.0;
      Kr, Ki      : Pair;
   begin
      for K in 0 .. L loop
         Kernels (Table, L, M, K, Alpha, Gamma, Kr, Ki);
         declare
            I     : constant Natural := 2 * Index (Top, L, K);
            Parts : constant array (1 .. 2) of Pair := [Kr, Ki];
            Sigma : constant array (1 .. 2) of Long_Float :=
              [Deviation (Std_Dev, I), Deviation (Std_Dev, I + 1)];
         begin
            for J in Parts'Range loop
               declare
                  X : constant Long_Float := Parts (J).Re * Sigma (J);
                  Y : constant Long_Float := Parts (J).Im * Sigma (J);
               begin
                  Vr := Vr + X * X;
                  Vi := Vi + Y * Y;
                  Cov := Cov + X * Y;
               end;
            end loop;
         end;
      end loop;
      return
        (Re         => Real (Vr),
         Im         => (if M = 0 then 0.0 else Real (Vi)),
         Covariance => (if M = 0 then 0.0 else Real (Cov)));
   end Variance_Of;

   procedure Rotate_U
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Alpha        : Real;
      Beta         : Real;
      Gamma        : Real;
      Uncertainty  : in out Variance_Array;
      Scratch      : in out Real_Array;
      Status       : out Error) is
   begin
      Rotation_Valid
        (Coefficients, Top, [Alpha, Beta, Gamma], Scratch, Status);
      Deviations (Std_Dev, Coefficients'Length, Status);
      Check_Length
        ("uncertainty", Uncertainty'Length, Coefficients'Length, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Rotate (Coefficients, Top, Alpha, Beta, Gamma, Scratch, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for L in 0 .. Top loop
         declare
            N     : constant Natural := (2 * L + 1)**2;
            Table : Real_Array renames
              Scratch (Scratch'First .. Scratch'First + N - 1);
         begin
            Wigner_D (L, Beta, Table, Status);
            if Status.Kind /= Ok then
               return;
            end if;
            for M in 0 .. L loop
               Uncertainty (Uncertainty'First + Index (Top, L, M)) :=
                 Variance_Of (Table, Std_Dev, Top, L, M, Alpha, Gamma);
            end loop;
         end;
      end loop;
   end Rotate_U;

   procedure Power_Spectrum
     (Coefficients : Complex_Array;
      Top          : Natural;
      Output       : in out Real_Array;
      Status       : out Error) is
   begin
      Status := (Kind => Ok);
      Coefficients_Valid (Coefficients, Top, Status);
      Check_Length ("out", Output'Length, Top + 1, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for L in 0 .. Top loop
         declare
            Sum : Long_Float := 0.0;
         begin
            for M in 0 .. L loop
               declare
                  A      : constant G.Complex :=
                    Coefficients (Coefficients'First + Index (Top, L, M));
                  Weight : constant Long_Float := (if M = 0 then 1.0 else 2.0);
                  Re     : constant Long_Float := Long_Float (A.Re);
                  Im     : constant Long_Float := Long_Float (A.Im);
               begin
                  Sum := Sum + Weight * (Re * Re + Im * Im);
               end;
            end loop;
            Output (Output'First + L) := Real (Sum / Num (2 * L + 1));
         end;
      end loop;
   end Power_Spectrum;

   --  The variance and the noise of the degree L, for Power_Spectrum_U.
   procedure Degree_Noise
     (Coefficients : Complex_Array;
      Std_Dev      : Real_Array;
      Top, L       : Natural;
      Std, Bias    : out Long_Float)
   is
      Variance, Noise : Long_Float := 0.0;
   begin
      for M in 0 .. L loop
         declare
            I      : constant Natural := Index (Top, L, M);
            A      : constant G.Complex :=
              Coefficients (Coefficients'First + I);
            Weight : constant Long_Float :=
              (if M = 0 then 1.0 else 2.0) / Num (2 * L + 1);
            Values : constant array (1 .. 2) of Long_Float :=
              [Long_Float (A.Re), Long_Float (A.Im)];
            Sigmas : constant array (1 .. 2) of Long_Float :=
              [Deviation (Std_Dev, 2 * I),
               (if M = 0 then 0.0 else Deviation (Std_Dev, 2 * I + 1))];
         begin
            for J in Values'Range loop
               declare
                  Derivative : constant Long_Float :=
                    2.0 * Weight * (Values (J) * Sigmas (J));
               begin
                  Variance := Variance + Derivative * Derivative;
                  Noise := Noise + Weight * Sigmas (J) * Sigmas (J);
               end;
            end loop;
         end;
      end loop;
      Std := D.Sqrt (Variance);
      Bias := Noise;
   end Degree_Noise;

   procedure Power_Spectrum_U
     (Coefficients : Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Output       : in out Real_Array;
      Uncertainty  : in out Real_Array;
      Noise_Bias   : in out Real_Array;
      Status       : out Error)
   is
      Std, Bias : Long_Float;
   begin
      Status := (Kind => Ok);
      Coefficients_Valid (Coefficients, Top, Status);
      if Status.Kind = Ok then
         Deviations (Std_Dev, Coefficients'Length, Status);
      end if;
      Check_Length ("uncertainty", Uncertainty'Length, Top + 1, Status);
      Check_Length ("noise_bias", Noise_Bias'Length, Top + 1, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Power_Spectrum (Coefficients, Top, Output, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for L in 0 .. Top loop
         Degree_Noise (Coefficients, Std_Dev, Top, L, Std, Bias);
         Uncertainty (Uncertainty'First + L) := Real (Std);
         Noise_Bias (Noise_Bias'First + L) := Real (Bias);
      end loop;
   end Power_Spectrum_U;

end Ricemath_Sht.Rotation;
