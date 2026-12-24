with Ricemath_Sht.Float_Ops;

package body Ricemath_Sht.Spin with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package D is new Ricemath_Sht.Float_Ops (Long_Float);
   package R is new Ricemath_Sht.Float_Ops (Real);

   type F64_Array is array (Natural range <>) of Long_Float;

   type Triple is record
      A : Long_Float := 0.0;
      B : Long_Float := 0.0;
      C : Long_Float := 0.0;
   end record;

   Step    : constant Long_Float := 1.0e100;
   Step_Ln : constant Long_Float := 230.2585092994046;
   Pi      : constant Long_Float := 3.141592653589793;
   Tau     : constant Long_Float := 6.283185307179586;
   Four_Pi : constant Long_Float := 4.0 * Pi;

   Ok_Value : constant Error := (Kind => Ok);

   function Invalid (Name, Reason : String) return Error
   renames Invalid_Input_Error;

   function Check_Spin (Spin : Integer) return Error is
   begin
      if Spin < -2 or else Spin > 2 then
         return Invalid ("spin", "must be from -2 to 2");
      end if;
      return Ok_Value;
   end Check_Spin;

   --  A length of at least Expected.
   function At_Least (Name : String; Found, Expected : Natural) return Error
   is
   begin
      if Found < Expected then
         return Length_Error (Name, Expected, Found);
      end if;
      return Ok_Value;
   end At_Least;

   --  A length of exactly Expected.
   function Exact (Name : String; Found, Expected : Natural) return Error is
   begin
      if Found /= Expected then
         return Length_Error (Name, Expected, Found);
      end if;
      return Ok_Value;
   end Exact;

   function First_Degree (Spin, M : Integer) return Natural
   is (Integer'Max (abs M, abs Spin));

   function Odd (N : Integer) return Boolean
   is (N mod 2 = 1);

   --  The scale (a logarithm) and the start value of the recurrence.
   procedure Walk_Start
     (Spin, M : Integer;
      C, S    : Long_Float;
      Scale   : out Long_Float;
      Cur     : out Long_Float)
   is
      A  : constant Integer := M;
      B  : constant Integer := -Spin;
      L0 : constant Natural := First_Degree (Spin, M);
      S0 : constant Natural := Integer'Max (B - A, 0);
      P  : constant Integer := 2 * L0 + B - A - 2 * S0;
      Q  : constant Integer := A - B + 2 * S0;

      function Lf (N : Natural) return Long_Float
      is (D.Log_Factorial (N));

      procedure Apply (E : Integer; X : Long_Float) is
      begin
         if E > 0 then
            if X = 0.0 then
               Cur := 0.0;
            else
               Scale := Scale + Long_Float (E) * D.Ln (abs X);
               if X < 0.0 and then Odd (E) then
                  Cur := -Cur;
               end if;
            end if;
         end if;
      end Apply;
   begin
      Scale :=
        0.5 * (Lf (L0 + A) + Lf (L0 - A) + Lf (L0 + B) + Lf (L0 - B))
        - Lf (L0 + B - S0)
        - Lf (S0)
        - Lf (A - B + S0)
        - Lf (L0 - A - S0);
      Cur := (if Odd (A - B + S0) then -1.0 else 1.0);
      Apply (P, C);
      Apply (Q, S);
   end Walk_Start;

   --  The next value of the three-term recurrence in degree.
   function Walk_Next
     (Fl, Fa, Fb, Cosb, Cur, Prev : Long_Float) return Long_Float
   is
      F1   : constant Long_Float := Fl + 1.0;
      Up   : constant Long_Float :=
        Fl
        * D.Sqrt (Long_Float'Max (F1 * F1 - Fa * Fa, 0.0))
        * D.Sqrt (Long_Float'Max (F1 * F1 - Fb * Fb, 0.0));
      Down : constant Long_Float :=
        F1
        * D.Sqrt (Long_Float'Max (Fl * Fl - Fa * Fa, 0.0))
        * D.Sqrt (Long_Float'Max (Fl * Fl - Fb * Fb, 0.0));
   begin
      return
        ((2.0 * Fl + 1.0) * (Fl * (Fl + 1.0) * Cosb - Fa * Fb) * Cur
         - Down * Prev)
        / Up;
   end Walk_Next;

   --  Walks Vals'Length degrees of the function from degree
   --  max (|m|, |spin|), without the phase. The recurrence runs on a scaled
   --  value, so a start below the range of Long_Float is exact.
   procedure Walk
     (Spin, M : Integer; Theta : Long_Float; Vals : out F64_Array)
   is
      L0    : constant Natural := First_Degree (Spin, M);
      Cosb  : constant Long_Float := D.Cos (Theta);
      Sign  : constant Long_Float := (if Odd (Spin) then -1.0 else 1.0);
      Fa    : constant Long_Float := Long_Float (M);
      Fb    : constant Long_Float := Long_Float (-Spin);
      S, C  : Long_Float;
      Scale : Long_Float;
      Cur   : Long_Float;
      Prev  : Long_Float := 0.0;
      Next  : Long_Float;
      Fl    : Long_Float;
   begin
      D.Sin_Cos (0.5 * Theta, S, C);
      Walk_Start (Spin, M, C, S, Scale, Cur);
      for I in Vals'Range loop
         Fl := Long_Float (L0 + (I - Vals'First));
         Vals (I) :=
           Sign * D.Sqrt ((2.0 * Fl + 1.0) / Four_Pi) * Cur * D.Exp (Scale);
         if Fl = 0.0 then
            Next := Cosb * Cur;
         else
            Next := Walk_Next (Fl, Fa, Fb, Cosb, Cur, Prev);
         end if;
         Prev := Cur;
         Cur := Next;
         if abs Cur > Step then
            Cur := Cur / Step;
            Prev := Prev / Step;
            Scale := Scale + Step_Ln;
         end if;
      end loop;
   end Walk;

   function Check_Point (Spin, M : Integer; Theta : Long_Float) return Error
   is
      Status : constant Error := Check_Spin (Spin);
   begin
      if Status.Kind /= Ok then
         return Status;
      elsif abs Long_Long_Integer (M) > Limit then
         return Invalid ("m", "exceeds supported degree");
      elsif not D.Is_Finite (Theta) then
         return Invalid ("theta", "must be finite");
      end if;
      return Ok_Value;
   end Check_Point;

   procedure Spin_Column
     (Spin   : Integer;
      M      : Integer;
      Theta  : Real;
      Output : in out Real_Array;
      Status : out Error)
   is
      Angle : constant Long_Float := R.To_F64 (Theta);
   begin
      Status := Check_Point (Spin, M, Angle);
      if Status.Kind /= Ok then
         return;
      end if;
      Status := At_Least ("out", Output'Length, 1);
      if Status.Kind /= Ok then
         return;
      end if;
      if Long_Long_Integer (First_Degree (Spin, M))
        + Long_Long_Integer (Output'Length)
        > Limit + 1
      then
         Status := Invalid ("out", "reaches a degree above 4096");
         return;
      end if;
      declare
         Vals : F64_Array (0 .. Output'Length - 1);
      begin
         Walk (Spin, M, Angle, Vals);
         for I in Vals'Range loop
            Output (Output'First + I) := R.From_F64 (Vals (I));
         end loop;
      end;
   end Spin_Column;

   procedure Spin_Value
     (Spin   : Integer;
      M      : Integer;
      Degree : Natural;
      Theta  : Real;
      Value  : out Real;
      Status : out Error)
   is
      Angle : constant Long_Float := R.To_F64 (Theta);
      L0    : constant Natural := First_Degree (Spin, M);
   begin
      Value := 0.0;
      Status := Check_Point (Spin, M, Angle);
      if Status.Kind /= Ok then
         return;
      end if;
      if Degree < L0 or else Degree > Limit then
         Status :=
           Invalid ("degree", "must be from max(|m|, |spin|) to 4096");
         return;
      end if;
      declare
         Vals : F64_Array (0 .. Degree - L0);
      begin
         Walk (Spin, M, Angle, Vals);
         Value := R.From_F64 (Vals (Vals'Last));
      end;
   end Spin_Value;

   type Ring_Info is record
      Z     : Long_Float;
      Count : Natural;
      Phi   : Long_Float;
   end record;

   --  The cosine, the number of pixels and the first longitude of ring I
   --  (from 1).
   function Ring (N, I : Natural) return Ring_Info is
      Near  : constant Natural := Natural'Min (I, 4 * N - I);
      Z     : Long_Float;
      Count : Natural;
      Shift : Long_Float;
   begin
      if Near < N then
         Z :=
           Long_Float (3 * N * N - Near * Near) / Long_Float (3 * N * N);
         Count := 4 * Near;
         Shift := 0.5;
      else
         Z := Long_Float (4 * N - 2 * Near) / Long_Float (3 * N);
         Count := 4 * N;
         Shift := (if Odd (Near + 1 - N) then 0.5 else 0.0);
      end if;
      if Near /= I then
         Z := -Z;
      end if;
      return (Z, Count, Tau * Shift / Long_Float (Count));
   end Ring;

   function Check_Side (N_Side : Natural) return Error is
   begin
      if N_Side = 0 or else N_Side > Limit then
         return Invalid ("n_side", "must be from 1 to 4096");
      end if;
      return Ok_Value;
   end Check_Side;

   procedure Equal_Area_Rings
     (N_Side : Natural; Output : in out Real_Array; Status : out Error) is
   begin
      Status := Check_Side (N_Side);
      if Status.Kind /= Ok then
         return;
      end if;
      Status := Exact ("out", Output'Length, 3 * (4 * N_Side - 1));
      if Status.Kind /= Ok then
         return;
      end if;
      for K in 0 .. 4 * N_Side - 2 loop
         declare
            Info : constant Ring_Info := Ring (N_Side, K + 1);
            Base : constant Integer := Output'First + 3 * K;
         begin
            Output (Base) := R.From_F64 (Info.Z);
            Output (Base + 1) := R.From_F64 (Long_Float (Info.Count));
            Output (Base + 2) := R.From_F64 (Info.Phi);
         end;
      end loop;
   end Equal_Area_Rings;

   function Spin_Scratch_Len (Top : Natural) return Natural is
   begin
      return
        Natural
          (Long_Long_Integer'Min
             (5 * Long_Long_Integer (Top) + 3,
              Long_Long_Integer (Natural'Last)));
   end Spin_Scratch_Len;

   procedure Equal_Area_Pixels
     (N_Side : Natural; Pixels : out Natural; Status : out Error) is
   begin
      Pixels := 0;
      Status := Check_Side (N_Side);
      if Status.Kind = Ok then
         Pixels := 12 * N_Side * N_Side;
      end if;
   end Equal_Area_Pixels;

   --  The index of the first coefficient of order M.
   function Block (Top : Natural; M : Integer) return Natural is
      J : constant Natural := abs M;
   begin
      if M < 0 then
         declare
            T : constant Natural := Top - J;
         begin
            return T * (T + 1) / 2;
         end;
      end if;
      return
        Top * (Top + 1) / 2
        + J * (Top + 1)
        - J * Natural'Max (J - 1, 0) / 2;
   end Block;

   procedure Spin_Coefficient_Index
     (Top    : Natural;
      L      : Natural;
      M      : Integer;
      Index  : out Natural;
      Status : out Error)
   is
      J : constant Long_Long_Integer := abs Long_Long_Integer (M);
   begin
      Index := 0;
      if Top > Limit then
         Status := Invalid ("top", "exceeds supported degree");
      elsif L > Top then
         Status := Invalid ("l", "must not exceed top");
      elsif J > Long_Long_Integer (L) then
         Status := Invalid ("m", "must not exceed l in absolute value");
      else
         Status := Ok_Value;
         Index := Block (Top, M) + L - Natural (J);
      end if;
   end Spin_Coefficient_Index;

   --  The number of degrees of order M that a transform of top degree Top
   --  uses.
   function Used (Spin, M : Integer; Top : Natural) return Natural is
      L0 : constant Natural := First_Degree (Spin, M);
   begin
      return (if L0 > Top then 0 else Top - L0 + 1);
   end Used;

   --  Fills Col with the used degrees of order M and gives their number.
   procedure Column
     (Spin, M : Integer;
      Theta   : Long_Float;
      Top     : Natural;
      Col     : in out Real_Array;
      N       : out Natural) is
   begin
      N := Used (Spin, M, Top);
      declare
         Vals : F64_Array (0 .. N - 1);
      begin
         Walk (Spin, M, Theta, Vals);
         for I in Vals'Range loop
            Col (Col'First + I) := R.From_F64 (Vals (I));
         end loop;
      end;
   end Column;

   --  The coefficient index of the first used degree of order M.
   function Start (Spin, M : Integer; Top : Natural) return Natural
   is (Block (Top, M) + First_Degree (Spin, M) - abs M);

   --  The phase m * (phi0 + 2 pi j / count) with the multiple of the full
   --  turn removed.
   function Phase
     (M : Integer; J, Count : Natural; Phi0 : Long_Float) return Long_Float
   is
      K : constant Long_Long_Integer :=
        (Long_Long_Integer (M) * Long_Long_Integer (J))
        mod Long_Long_Integer (Count);
   begin
      return Long_Float (M) * Phi0 + Tau * Long_Float (K) / Long_Float (Count);
   end Phase;

   function Check_Shape
     (Spin                                  : Integer;
      N_Side, Top, Coefficients, Map, Scratch : Natural) return Error
   is
      Status : Error := Check_Spin (Spin);
   begin
      if Status.Kind /= Ok then
         return Status;
      end if;
      Status := Check_Side (N_Side);
      if Status.Kind /= Ok then
         return Status;
      elsif Top > Limit then
         return Invalid ("top", "exceeds supported degree");
      end if;
      Status := Exact ("coefficients", Coefficients, (Top + 1) * (Top + 1));
      if Status.Kind /= Ok then
         return Status;
      end if;
      Status := Exact ("map", Map, 12 * N_Side * N_Side);
      if Status.Kind /= Ok then
         return Status;
      end if;
      return At_Least ("scratch", Scratch, Spin_Scratch_Len (Top));
   end Check_Shape;

   function All_Finite (V : Complex_Array; Name : String) return Error is
   begin
      for X of V loop
         if not R.Is_Finite (X.Re) or else not R.Is_Finite (X.Im) then
            return Invalid (Name, "must be finite");
         end if;
      end loop;
      return Ok_Value;
   end All_Finite;

   function Check_Dev (Std_Dev : Real_Array; Samples : Natural) return Error
   is
      Status : Error := Ok_Value;
   begin
      if Std_Dev'Length /= 1 then
         Status := Exact ("std_dev", Std_Dev'Length, 2 * Samples);
         if Status.Kind /= Ok then
            return Status;
         end if;
      end if;
      for X of Std_Dev loop
         if not R.Is_Finite (X) or else X < 0.0 then
            return Invalid ("std_dev", "must be finite and nonnegative");
         end if;
      end loop;
      return Ok_Value;
   end Check_Dev;

   --  The variances of the real and the imaginary part of sample I.
   procedure Dev
     (Std_Dev : Real_Array; I : Natural; Var_Re, Var_Im : out Long_Float)
   is
      Re : constant Natural := (if Std_Dev'Length = 1 then 0 else 2 * I);
      Im : constant Natural := (if Std_Dev'Length = 1 then 0 else 2 * I + 1);
      A  : constant Long_Float := R.To_F64 (Std_Dev (Std_Dev'First + Re));
      B  : constant Long_Float := R.To_F64 (Std_Dev (Std_Dev'First + Im));
   begin
      Var_Re := A * A;
      Var_Im := B * B;
   end Dev;

   --  For each order: the sums over the degrees of the coefficients times
   --  the function. Scratch holds the column, then the pairs of the sums.
   procedure Synth_Columns
     (Spin         : Integer;
      Coefficients : Complex_Array;
      Top          : Natural;
      Theta        : Long_Float;
      Scratch      : in out Real_Array)
   is
      First_Col : constant Integer := Scratch'First;
      Rest      : constant Integer := Scratch'First + Top + 1;
      N         : Natural;
      First     : Integer;
      Sum_Re    : Long_Float;
      Sum_Im    : Long_Float;
      Y         : Long_Float;
   begin
      for M in -Top .. Top loop
         Column (Spin, M, Theta, Top, Scratch (First_Col .. Rest - 1), N);
         Sum_Re := 0.0;
         Sum_Im := 0.0;
         First := Coefficients'First + Start (Spin, M, Top);
         for T in 0 .. N - 1 loop
            Y := R.To_F64 (Scratch (First_Col + T));
            Sum_Re := Sum_Re + R.To_F64 (Coefficients (First + T).Re) * Y;
            Sum_Im := Sum_Im + R.To_F64 (Coefficients (First + T).Im) * Y;
         end loop;
         Scratch (Rest + 2 * (M + Top)) := R.From_F64 (Sum_Re);
         Scratch (Rest + 2 * (M + Top) + 1) := R.From_F64 (Sum_Im);
      end loop;
   end Synth_Columns;

   --  The pixels of one ring from the sums of the orders.
   procedure Synth_Pixels
     (Top     : Natural;
      Info    : Ring_Info;
      Offset  : Natural;
      Scratch : Real_Array;
      Map     : in out Complex_Array)
   is
      Rest   : constant Integer := Scratch'First + Top + 1;
      S, C   : Long_Float;
      Re, Im : Long_Float;
      Val_Re : Long_Float;
      Val_Im : Long_Float;
   begin
      for J in 0 .. Info.Count - 1 loop
         Val_Re := 0.0;
         Val_Im := 0.0;
         for M in -Top .. Top loop
            D.Sin_Cos (Phase (M, J, Info.Count, Info.Phi), S, C);
            Re := R.To_F64 (Scratch (Rest + 2 * (M + Top)));
            Im := R.To_F64 (Scratch (Rest + 2 * (M + Top) + 1));
            Val_Re := Val_Re + Re * C - Im * S;
            Val_Im := Val_Im + Re * S + Im * C;
         end loop;
         Map (Map'First + Offset + J) :=
           (Re => R.From_F64 (Val_Re), Im => R.From_F64 (Val_Im));
      end loop;
   end Synth_Pixels;

   procedure Spin_Synthesis
     (Spin         : Integer;
      Coefficients : Complex_Array;
      Top          : Natural;
      N_Side       : Natural;
      Map          : in out Complex_Array;
      Scratch      : in out Real_Array;
      Status       : out Error)
   is
      Offset : Natural := 0;
   begin
      Status :=
        Check_Shape
          (Spin,
           N_Side,
           Top,
           Coefficients'Length,
           Map'Length,
           Scratch'Length);
      if Status.Kind /= Ok then
         return;
      end if;
      Status := All_Finite (Coefficients, "coefficients");
      if Status.Kind /= Ok then
         return;
      end if;
      for I in 1 .. 4 * N_Side - 1 loop
         declare
            Info  : constant Ring_Info := Ring (N_Side, I);
            Theta : constant Long_Float := D.Acos (Info.Z);
         begin
            Synth_Columns (Spin, Coefficients, Top, Theta, Scratch);
            Synth_Pixels (Top, Info, Offset, Scratch, Map);
            Offset := Offset + Info.Count;
         end;
      end loop;
   end Spin_Synthesis;

end Ricemath_Sht.Spin;
