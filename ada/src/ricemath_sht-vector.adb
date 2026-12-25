with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Sht.Vector
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   use Ada.Numerics.Long_Elementary_Functions;

   subtype Cx is Sp.G.Complex;

   Limit : constant := 4096;

   function Invalid (Name, Reason : String) return Error
   is (Invalid_Input_Error (Name, Reason));

   function Exact (Name : String; Found, Expected : Natural) return Error
   is (if Found = Expected
       then (Kind => Ok)
       else Length_Error (Name, Expected, Found));

   function At_Least (Name : String; Found, Expected : Natural) return Error
   is (if Found >= Expected
       then (Kind => Ok)
       else Length_Error (Name, Expected, Found));

   function Num (I : Natural) return Long_Float
   is (Long_Float (I));

   function Scalar_Len (Top : Natural) return Natural
   is ((Top + 1) * (Top + 2) / 2);

   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Kappa (L : Natural) return Long_Float
   is (Sqrt (Num (L) * (Num (L) + 1.0)));

   function Sign (M : Natural) return Long_Float
   is (if M mod 2 = 0 then 1.0 else -1.0);

   function Index (Top, L, M : Natural) return Natural
   is (M * (2 * Top + 3 - M) / 2 + L - M);

   function Spin_Index (Top, L : Natural; M : Integer) return Natural is
      Result : Natural;
      Status : Error;
   begin
      Sp.Spin_Coefficient_Index (Top, L, M, Result, Status);
      return Result;
   end Spin_Index;

   procedure Check_Common (Top : Natural; Radius : Real; Status : out Error) is
   begin
      Status := (Kind => Ok);
      if Top > Limit then
         Status := Invalid ("top", "exceeds supported degree");
      elsif not Finite (Radius) or else Radius <= 0.0 then
         Status := Invalid ("radius", "must be finite and positive");
      end if;
   end Check_Common;

   procedure Check_Side (N_Side : Natural; Status : out Error) is
   begin
      Status := (Kind => Ok);
      if N_Side = 0 or else N_Side > Limit then
         Status := Invalid ("n_side", "must be from 1 to 4096");
      end if;
   end Check_Side;

   procedure Check_Scalar
     (C : Complex_Array; Top : Natural; Name : String; Status : out Error) is
   begin
      Status := Exact (Name, C'Length, Scalar_Len (Top));
      if Status.Kind /= Ok then
         return;
      end if;
      for V of C loop
         if not Finite (V.Re) or else not Finite (V.Im) then
            Status := Invalid (Name, "must be finite");
            return;
         end if;
      end loop;
      for L in 0 .. Top loop
         if C (C'First + L).Im /= 0.0 then
            Status := Invalid (Name, "order 0 must have no imaginary part");
            return;
         end if;
      end loop;
   end Check_Scalar;

   --  The checks that the synthesis procedures share.
   procedure Check_Synthesis
     (Top     : Natural;
      Radius  : Real;
      N_Side  : Natural;
      North   : Real_Array;
      East    : Real_Array;
      Work    : Complex_Array;
      Scratch : Real_Array;
      Status  : out Error)
   is
      Pixels : constant Natural := 12 * N_Side * N_Side;
   begin
      Check_Common (Top, Radius, Status);
      if Status.Kind = Ok then
         Check_Side (N_Side, Status);
      end if;
      if Status.Kind = Ok then
         Status := Exact ("north", North'Length, Pixels);
      end if;
      if Status.Kind = Ok then
         Status := Exact ("east", East'Length, Pixels);
      end if;
      if Status.Kind = Ok then
         Status :=
           At_Least ("work", Work'Length, Vector_Work_Len (Top, N_Side));
      end if;
      if Status.Kind = Ok then
         Status :=
           At_Least ("scratch", Scratch'Length, Sp.Spin_Scratch_Len (Top));
      end if;
   end Check_Synthesis;

   --  Writes the spin-1 coefficients of one order m of degree l.
   procedure Put_Spin
     (Spin      : in out Complex_Array;
      Top, L, M : Natural;
      K         : Long_Float;
      G, C      : Cx;
      Has_Curl  : Boolean)
   is
      Cr : constant Long_Float :=
        (if Has_Curl then Long_Float (C.Re) else 0.0);
      Ci : constant Long_Float :=
        (if Has_Curl then Long_Float (C.Im) else 0.0);
      Gr : constant Long_Float := Long_Float (G.Re);
      Gi : constant Long_Float := Long_Float (G.Im);
      S  : constant Long_Float := Sign (M) * K;
   begin
      Spin (Spin'First + Spin_Index (Top, L, M)) :=
        (Re => Real (K * (Gr - Ci)), Im => Real (K * (Gi + Cr)));
      Spin (Spin'First + Spin_Index (Top, L, -M)) :=
        (Re => Real (S * (Gr + Ci)), Im => Real (S * (Cr - Gi)));
   end Put_Spin;

   procedure Synthesize
     (Gradient : Complex_Array;
      Curl     : Complex_Array;
      Has_Curl : Boolean;
      Top      : Natural;
      Radius   : Real;
      N_Side   : Natural;
      North    : in out Real_Array;
      East     : in out Real_Array;
      Work     : in out Complex_Array;
      Scratch  : in out Real_Array;
      Status   : out Error)
   is
      Pixels : constant Natural := 12 * N_Side * N_Side;
      Count  : constant Natural := (Top + 1) * (Top + 1);
      B      : constant Natural := Work'First;
      R      : constant Long_Float := Long_Float (Radius);
      K      : Long_Float;
      Zero   : constant Cx := (Re => 0.0, Im => 0.0);
   begin
      Check_Common (Top, Radius, Status);
      if Status.Kind = Ok then
         Check_Side (N_Side, Status);
      end if;
      if Status.Kind = Ok then
         Check_Scalar (Gradient, Top, "gradient", Status);
      end if;
      if Status.Kind = Ok and then Has_Curl then
         Check_Scalar (Curl, Top, "curl", Status);
      end if;
      if Status.Kind = Ok then
         Check_Synthesis
           (Top, Radius, N_Side, North, East, Work, Scratch, Status);
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      Work (B .. B + Count - 1) := [others => Zero];
      for L in 1 .. Top loop
         K := Kappa (L) / R;
         for M in 0 .. L loop
            Put_Spin
              (Work (B .. B + Count - 1),
               Top,
               L,
               M,
               K,
               Gradient (Gradient'First + Index (Top, L, M)),
               (if Has_Curl
                then Curl (Curl'First + Index (Top, L, M))
                else Zero),
               Has_Curl);
         end loop;
      end loop;
      Sp.Spin_Synthesis
        (1,
         Work (B .. B + Count - 1),
         Top,
         N_Side,
         Work (B + Count .. B + Count + Pixels - 1),
         Scratch,
         Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for I in 0 .. Pixels - 1 loop
         North (North'First + I) := Work (B + Count + I).Re;
         East (East'First + I) := -Work (B + Count + I).Im;
      end loop;
   end Synthesize;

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
      Status   : out Error) is
   begin
      Synthesize
        (Gradient,
         Curl,
         True,
         Top,
         Radius,
         N_Side,
         North,
         East,
         Work,
         Scratch,
         Status);
   end Vector_Synthesis;

   procedure Gradient_Field
     (Coefficients : Complex_Array;
      Top          : Natural;
      Radius       : Real;
      N_Side       : Natural;
      North        : in out Real_Array;
      East         : in out Real_Array;
      Work         : in out Complex_Array;
      Scratch      : in out Real_Array;
      Status       : out Error) is
   begin
      Synthesize
        (Coefficients,
         Coefficients,
         False,
         Top,
         Radius,
         N_Side,
         North,
         East,
         Work,
         Scratch,
         Status);
   end Gradient_Field;

   --  The spin-1 coefficients of the field, left in Work after the map and
   --  the residual (offset 2 * pixels).
   procedure Analyse
     (North      : Real_Array;
      East       : Real_Array;
      N_Side     : Natural;
      Top        : Natural;
      Radius     : Real;
      Iterations : Natural;
      Work       : in out Complex_Array;
      Scratch    : in out Real_Array;
      Status     : out Error)
   is
      Pixels : constant Natural := 12 * N_Side * N_Side;
      Count  : constant Natural := (Top + 1) * (Top + 1);
      B      : constant Natural := Work'First;
   begin
      Check_Synthesis
        (Top, Radius, N_Side, North, East, Work, Scratch, Status);
      if Status.Kind = Ok then
         for V of North loop
            if not Finite (V) then
               Status := Invalid ("north", "north and east must be finite");
            end if;
         end loop;
         for V of East loop
            if not Finite (V) then
               Status := Invalid ("north", "north and east must be finite");
            end if;
         end loop;
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for I in 0 .. Pixels - 1 loop
         Work (B + I) :=
           (Re => North (North'First + I), Im => -East (East'First + I));
      end loop;
      Sp.Spin_Analysis_Refined
        (1,
         Work (B .. B + Pixels - 1),
         N_Side,
         Top,
         Iterations,
         Work (B + 2 * Pixels .. B + 2 * Pixels + Count - 1),
         Work (B + Pixels .. B + 2 * Pixels - 1),
         Work (B + 2 * Pixels + Count .. B + 2 * Pixels + 2 * Count - 1),
         Scratch,
         Status);
   end Analyse;

   type Part is (Gradient_Part, Curl_Part);

   --  Writes one scalar part from the spin coefficients in Work.
   procedure Extract
     (Work    : Complex_Array;
      Top     : Natural;
      Radius  : Real;
      N_Side  : Natural;
      Laplace : Boolean;
      Which   : Part;
      Items   : in out Complex_Array)
   is
      Pixels : constant Natural := 12 * N_Side * N_Side;
      Base   : constant Natural := Work'First + 2 * Pixels;
      R      : constant Long_Float := Long_Float (Radius);
      K      : Long_Float;
      F      : Long_Float;
      A, B   : Cx;
      S      : Long_Float;
      Re, Im : Long_Float;
   begin
      for L in 0 .. Top loop
         K := (if L = 0 then 0.0 else R / Kappa (L));
         F := (if Laplace then -Num (L) * (Num (L) + 1.0) / (R * R) else 1.0);
         for M in 0 .. L loop
            A := Work (Base + Spin_Index (Top, L, M));
            B := Work (Base + Spin_Index (Top, L, -M));
            S := Sign (M);
            if Which = Gradient_Part then
               Re := (Long_Float (A.Re) + S * Long_Float (B.Re)) / 2.0;
               Im := (Long_Float (A.Im) - S * Long_Float (B.Im)) / 2.0;
               Im := (if M = 0 then 0.0 else Im);
            else
               Re := (Long_Float (A.Im) + S * Long_Float (B.Im)) / 2.0;
               Im := (Long_Float (A.Re) - S * Long_Float (B.Re)) / 2.0;
               Im := (if M = 0 then 0.0 else -Im);
            end if;
            Items (Items'First + Index (Top, L, M)) :=
              (Re => Real (F * K * Re), Im => Real (F * K * Im));
         end loop;
      end loop;
   end Extract;

   --  Curl part: Re is the imaginary part of (a - (-1)^m conj b) / 2, with
   --  the sign of the Rust code.
   procedure Analyse_Part
     (North      : Real_Array;
      East       : Real_Array;
      N_Side     : Natural;
      Top        : Natural;
      Radius     : Real;
      Iterations : Natural;
      Which      : Part;
      Items      : in out Complex_Array;
      Work       : in out Complex_Array;
      Scratch    : in out Real_Array;
      Status     : out Error) is
   begin
      Status := Exact ("out", Items'Length, Scalar_Len (Top));
      if Status.Kind = Ok then
         Analyse
           (North,
            East,
            N_Side,
            Top,
            Radius,
            Iterations,
            Work,
            Scratch,
            Status);
      end if;
      if Status.Kind = Ok then
         Extract (Work, Top, Radius, N_Side, True, Which, Items);
      end if;
   end Analyse_Part;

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
      Status     : out Error) is
   begin
      Status := Exact ("gradient", Gradient'Length, Scalar_Len (Top));
      if Status.Kind = Ok then
         Status := Exact ("curl", Curl'Length, Scalar_Len (Top));
      end if;
      if Status.Kind = Ok then
         Analyse
           (North,
            East,
            N_Side,
            Top,
            Radius,
            Iterations,
            Work,
            Scratch,
            Status);
      end if;
      if Status.Kind = Ok then
         Extract (Work, Top, Radius, N_Side, False, Gradient_Part, Gradient);
         Extract (Work, Top, Radius, N_Side, False, Curl_Part, Curl);
      end if;
   end Vector_Analysis;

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
      Status     : out Error) is
   begin
      Analyse_Part
        (North,
         East,
         N_Side,
         Top,
         Radius,
         Iterations,
         Gradient_Part,
         Items,
         Work,
         Scratch,
         Status);
   end Divergence;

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
      Status     : out Error) is
   begin
      Analyse_Part
        (North,
         East,
         N_Side,
         Top,
         Radius,
         Iterations,
         Curl_Part,
         Items,
         Work,
         Scratch,
         Status);
   end Vertical_Curl;

   type Diagonal_Kind is (Laplace, Inverse, Smooth);

   function Factor
     (Kind : Diagonal_Kind; L : Natural; R, Sigma : Long_Float)
      return Long_Float
   is
      Eigen : constant Long_Float := Num (L) * (Num (L) + 1.0);
   begin
      case Kind is
         when Laplace =>
            return -Eigen / (R * R);

         when Inverse =>
            return (if L = 0 then 0.0 else -(R * R) / Eigen);

         when Smooth  =>
            return Exp (-Eigen * Sigma * Sigma / (2.0 * R * R));
      end case;
   end Factor;

   procedure Check_Deviation
     (Std_Dev     : Real_Array;
      N           : Natural;
      Uncertainty : Variance_Array;
      Status      : out Error) is
   begin
      Status := (Kind => Ok);
      if Std_Dev'Length /= 1 then
         Status := Exact ("std_dev", Std_Dev'Length, 2 * N);
      end if;
      if Status.Kind = Ok then
         for X of Std_Dev loop
            if not Finite (X) or else X < 0.0 then
               Status := Invalid ("std_dev", "must be finite and nonnegative");
               return;
            end if;
         end loop;
         Status := Exact ("uncertainty", Uncertainty'Length, N);
      end if;
   end Check_Deviation;

   procedure Check_Diagonal
     (Coefficients : Complex_Array;
      Top          : Natural;
      Radius       : Real;
      Kind         : Diagonal_Kind;
      Sigma        : Real;
      Status       : out Error) is
   begin
      Check_Common (Top, Radius, Status);
      if Status.Kind = Ok
        and then Kind = Smooth
        and then (not Finite (Sigma) or else Sigma < 0.0)
      then
         Status := Invalid ("sigma", "must be finite and not negative");
      end if;
      if Status.Kind = Ok then
         Check_Scalar (Coefficients, Top, "coefficients", Status);
      end if;
   end Check_Diagonal;

   --  The variance of item I after the factor F.
   procedure Set_Variance
     (Std_Dev     : Real_Array;
      I, M        : Natural;
      F           : Long_Float;
      Uncertainty : in out Variance_Array)
   is
      Single : constant Boolean := Std_Dev'Length = 1;
      A      : constant Long_Float :=
        Long_Float (Std_Dev (Std_Dev'First + (if Single then 0 else 2 * I)))
        * F;
      B      : constant Long_Float :=
        Long_Float
          (Std_Dev (Std_Dev'First + (if Single then 0 else 2 * I + 1)))
        * F;
   begin
      Uncertainty (Uncertainty'First + I) :=
        (Re         => Real (A * A),
         Im         => Real (if M = 0 then 0.0 else B * B),
         Covariance => 0.0);
   end Set_Variance;

   procedure Diagonal
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      With_Std     : Boolean;
      Top          : Natural;
      Radius       : Real;
      Kind         : Diagonal_Kind;
      Sigma        : Real;
      Uncertainty  : in out Variance_Array;
      Status       : out Error)
   is
      F : Long_Float;
      I : Natural;
   begin
      Check_Diagonal (Coefficients, Top, Radius, Kind, Sigma, Status);
      if Status.Kind = Ok and then With_Std then
         Check_Deviation (Std_Dev, Coefficients'Length, Uncertainty, Status);
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for L in 0 .. Top loop
         F := Factor (Kind, L, Long_Float (Radius), Long_Float (Sigma));
         for M in 0 .. L loop
            I := Index (Top, L, M);
            Coefficients (Coefficients'First + I) :=
              (Re =>
                 Real
                   (F * Long_Float (Coefficients (Coefficients'First + I).Re)),
               Im =>
                 Real
                   (F
                    * Long_Float (Coefficients (Coefficients'First + I).Im)));
            if With_Std then
               Set_Variance (Std_Dev, I, M, F, Uncertainty);
            end if;
         end loop;
      end loop;
   end Diagonal;

   No_Std : constant Real_Array (1 .. 0) := [];

   procedure Plain
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Radius       : Real;
      Kind         : Diagonal_Kind;
      Sigma        : Real;
      Status       : out Error)
   is
      None : Variance_Array (1 .. 0);
   begin
      Diagonal
        (Coefficients, No_Std, False, Top, Radius, Kind, Sigma, None, Status);
   end Plain;

   procedure Laplacian
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Radius       : Real;
      Status       : out Error) is
   begin
      Plain (Coefficients, Top, Radius, Laplace, 0.0, Status);
   end Laplacian;

   procedure Inverse_Laplacian
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Radius       : Real;
      Status       : out Error) is
   begin
      Plain (Coefficients, Top, Radius, Inverse, 0.0, Status);
   end Inverse_Laplacian;

   procedure Gaussian_Smooth
     (Coefficients : in out Complex_Array;
      Top          : Natural;
      Radius       : Real;
      Sigma        : Real;
      Status       : out Error) is
   begin
      Plain (Coefficients, Top, Radius, Smooth, Sigma, Status);
   end Gaussian_Smooth;

   procedure Laplacian_U
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Radius       : Real;
      Uncertainty  : in out Variance_Array;
      Status       : out Error) is
   begin
      Diagonal
        (Coefficients,
         Std_Dev,
         True,
         Top,
         Radius,
         Laplace,
         0.0,
         Uncertainty,
         Status);
   end Laplacian_U;

   procedure Inverse_Laplacian_U
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Radius       : Real;
      Uncertainty  : in out Variance_Array;
      Status       : out Error) is
   begin
      Diagonal
        (Coefficients,
         Std_Dev,
         True,
         Top,
         Radius,
         Inverse,
         0.0,
         Uncertainty,
         Status);
   end Inverse_Laplacian_U;

   procedure Gaussian_Smooth_U
     (Coefficients : in out Complex_Array;
      Std_Dev      : Real_Array;
      Top          : Natural;
      Radius       : Real;
      Sigma        : Real;
      Uncertainty  : in out Variance_Array;
      Status       : out Error) is
   begin
      Diagonal
        (Coefficients,
         Std_Dev,
         True,
         Top,
         Radius,
         Smooth,
         Sigma,
         Uncertainty,
         Status);
   end Gaussian_Smooth_U;

end Ricemath_Sht.Vector;
