with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Float_Ops;
with Ricemath_Sht.Rotation;

package body Rotation_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;

   package Rd is new Ricemath_Sht.Rotation (Long_Float);
   package Rs is new Ricemath_Sht.Rotation (Float);
   package Ops is new Ricemath_Sht.Float_Ops (Long_Float);

   use type Rd.G.Complex;
   use type Rd.G.Complex_Variance;

   function Arg (Row : Replay.Fixture_Row; I : Positive) return String
   is (Row.Args.Element (I));

   function Number (I : Natural) return Long_Float
   is (Long_Float (I));

   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when others        => "none");

   function Scratch_Size (Top : Natural) return Natural
   is ((2 * Top + 1)**2 + 2 * (Top + 1));

   --  The coefficients of the Rust tests: sin (i + 0.3) and cos (0.7 i).
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
   function Samples (Top : Natural) return S.Complex_Array;

   function Samples (Top : Natural) return S.Complex_Array is
      Result : S.Complex_Array (0 .. (Top + 1) * (Top + 2) / 2 - 1);
      Sn, Cs : Long_Float;
   begin
      for I in Result'Range loop
         Ops.Sin_Cos (Number (I) + 0.3, Sn, Cs);
         Result (I).Re := S.Real (Sn);
         Result (I).Im :=
           (if I <= Top then 0.0 else S.Real (Ops.Cos (Number (I) * 0.7)));
      end loop;
      return Result;
   end Samples;

   --  The replay with the tolerances of the Rust replay: 128 epsilon for
   --  wigner_d and 256 epsilon for rotate and power_spectrum.
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
   procedure Replay_For;

   procedure Replay_For is
      Eps : constant Long_Float := Long_Float (S.Real'Epsilon);
      St  : Error;

      procedure Compare
        (Row     : Replay.Fixture_Row;
         Got     : S.Real_Array;
         Factor  : Long_Float;
         Context : String)
      is
         Good : Boolean;
         Want : constant Fixture_Reader.Field_Vectors.Vector :=
           Replay.Items (Row.Value.Element (1), Good);
      begin
         Assert (Good and then Natural (Want.Length) = Got'Length, "len");
         for I in Got'Range loop
            Assert
              (Replay.Within
                 (Long_Float (Got (I)),
                  Fixture_Reader.Parse (Want.Element (I - Got'First + 1))
                    .Value,
                  Factor * Eps,
                  Replay.Scale_Of (Row)),
               Context & Natural'Image (I));
         end loop;
      end Compare;

      procedure Flat_Of
        (Row : Replay.Fixture_Row; Index : Positive; A : out S.Complex_Array)
      is
         Good : Boolean;
         Flat : constant Fixture_Reader.Field_Vectors.Vector :=
           Replay.Items (Arg (Row, Index), Good);
      begin
         Assert (Good and then Natural (Flat.Length) = 2 * A'Length, "args");
         for I in A'Range loop
            A (I) :=
              (Re =>
                 S.Real
                   (Fixture_Reader.Parse (Flat.Element (2 * I + 1)).Value),
               Im =>
                 S.Real
                   (Fixture_Reader.Parse (Flat.Element (2 * I + 2)).Value));
         end loop;
      end Flat_Of;

      function Real_Arg (Row : Replay.Fixture_Row; I : Positive) return S.Real
      is (S.Real (Fixture_Reader.Parse (Arg (Row, I)).Value));

      Winners : constant Replay.Rows_Result := Replay.Rows ("wigner_d");
      Spins   : constant Replay.Rows_Result := Replay.Rows ("rotate");
      Powers  : constant Replay.Rows_Result := Replay.Rows ("power_spectrum");
   begin
      Assert (Winners.Ok and Spins.Ok and Powers.Ok, "fixture rows");
      Assert (Natural (Winners.Items.Length) = 12, "12 wigner_d rows");
      Assert (Natural (Spins.Items.Length) = 2, "2 rotate rows");
      Assert (Natural (Powers.Items.Length) = 4, "4 power_spectrum rows");
      for Row of Winners.Items loop
         declare
            L         : constant Natural := Natural'Value (Arg (Row, 1));
            Out_Items : S.Real_Array (0 .. (2 * L + 1)**2 - 1) :=
              [others => 0.0];
         begin
            S.Wigner_D (L, Real_Arg (Row, 2), Out_Items, St);
            Assert (St.Kind = Ok, "wigner_d row");
            Compare (Row, Out_Items, 128.0, "wigner_d");
         end;
      end loop;
      for Row of Spins.Items loop
         declare
            Top     : constant Natural := Natural'Value (Arg (Row, 1));
            A       : S.Complex_Array (0 .. (Top + 1) * (Top + 2) / 2 - 1);
            Scratch : S.Real_Array (0 .. Scratch_Size (Top) - 1) :=
              [others => 0.0];
            Flat    : S.Real_Array (0 .. 2 * A'Length - 1);
         begin
            Flat_Of (Row, 5, A);
            S.Rotate
              (A,
               Top,
               Real_Arg (Row, 2),
               Real_Arg (Row, 3),
               Real_Arg (Row, 4),
               Scratch,
               St);
            Assert (St.Kind = Ok, "rotate row");
            for I in A'Range loop
               Flat (2 * I) := A (I).Re;
               Flat (2 * I + 1) := A (I).Im;
            end loop;
            Compare (Row, Flat, 256.0, "rotate");
         end;
      end loop;
      for Row of Powers.Items loop
         declare
            Top   : constant Natural := Natural'Value (Arg (Row, 1));
            A     : S.Complex_Array (0 .. (Top + 1) * (Top + 2) / 2 - 1);
            Items : S.Real_Array (0 .. Top) := [others => 0.0];
         begin
            Flat_Of (Row, 2, A);
            S.Power_Spectrum (A, Top, Items, St);
            Assert (St.Kind = Ok, "power_spectrum row");
            Compare (Row, Items, 256.0, "power_spectrum");
         end;
      end loop;
   end Replay_For;

   procedure Replay_Double is new Replay_For (Rd);
   procedure Replay_Single is new Replay_For (Rs);

   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Double;
      Replay_Single;
   end Check_Replay;

   --  Port of inverse_power_and_degree_locality.
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
      with function Make (Top : Natural) return S.Complex_Array;
   procedure Properties;

   procedure Properties is
      use S;
      Eps   : constant Long_Float := Long_Float (S.Real'Epsilon);
      Limit : constant Long_Float := 512.0 * Eps;
      Tops  : constant array (1 .. 5) of Natural := [0, 2, 7, 16, 32];
      St    : Error;
      Alpha : constant S.Real := 0.37;
      Beta  : constant S.Real := 1.19;
      Gamma : constant S.Real := -0.83;
   begin
      for Top of Tops loop
         declare
            Input  : constant S.Complex_Array := Make (Top);
            A      : S.Complex_Array := Input;
            Work   : S.Real_Array (0 .. Scratch_Size (Top) - 1) :=
              [others => 0.0];
            Before : S.Real_Array (0 .. Top) := [others => 0.0];
            After  : S.Real_Array (0 .. Top) := [others => 0.0];
         begin
            S.Power_Spectrum (A, Top, Before, St);
            S.Rotate (A, Top, Alpha, Beta, Gamma, Work, St);
            Assert (St.Kind = Ok, "rotate");
            S.Power_Spectrum (A, Top, After, St);
            for I in 0 .. Top loop
               Assert
                 (abs (Long_Float (Before (I)) - Long_Float (After (I)))
                  < Limit,
                  "power is kept");
            end loop;
            S.Rotate (A, Top, -Gamma, -Beta, -Alpha, Work, St);
            for I in A'Range loop
               Assert
                 (abs (Long_Float (A (I).Re - Input (I).Re)) < Limit
                  and then abs (Long_Float (A (I).Im - Input (I).Im)) < Limit,
                  "inverse rotation");
            end loop;
            --  A degree cannot receive power from another degree.
            A := [others => S.G.Complex_Zero];
            A (Top).Re := 1.0;
            S.Rotate (A, Top, Alpha, Beta, Gamma, Work, St);
            S.Power_Spectrum (A, Top, After, St);
            for I in 0 .. Top - 1 loop
               Assert (After (I) = 0.0, "degree locality");
            end loop;
         end;
      end loop;
   end Properties;

   function Make_Double is new Samples (Rd);
   function Make_Single is new Samples (Rs);

   procedure Properties_Double is new Properties (Rd, Make_Double);
   procedure Properties_Single is new Properties (Rs, Make_Single);

   procedure Check_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Properties_Double;
      Properties_Single;
   end Check_Properties;

   --  Port of degree_1024_stability.
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
   procedure High_Degree;

   procedure High_Degree is
      type Real_Access is access S.Real_Array;
      type Natural_Triple is array (1 .. 3) of Natural;
      L     : constant := 1024;
      N     : constant := 2 * L + 1;
      Eps   : constant Long_Float := Long_Float (S.Real'Epsilon);
      Betas : constant array (1 .. 6) of Long_Float :=
        [0.000_001,
         0.5,
         1.570_796_326_794_896_6,
         2.25,
         3.141_592_653_589_793,
         -0.75];
      D     : constant Real_Access := new S.Real_Array (0 .. N * N - 1);
      Rows  : constant array (1 .. 8) of Natural :=
        [0, 1, 255, 511, 1024, 1536, 2047, 2048];
      St    : Error;
   begin
      for Beta of Betas loop
         declare
            Err    : Long_Float := 0.0;
            Sn, Cs : Long_Float;
            Log_Ch : Long_Float := 0.0;
         begin
            S.Wigner_D (L, S.Real (Beta), D.all, St);
            Assert (St.Kind = Ok, "wigner_d 1024");
            for R of Rows loop
               for Tt of Natural_Triple'(R, (R + 1) mod N, (R + 37) mod N) loop
                  declare
                     Dot : Long_Float := 0.0;
                  begin
                     for B in 0 .. N - 1 loop
                        Dot :=
                          Dot
                          + Long_Float (D (R * N + B))
                            * Long_Float (D (Tt * N + B));
                     end loop;
                     Err :=
                       Long_Float'Max
                         (Err, abs (Dot - (if R = Tt then 1.0 else 0.0)));
                  end;
               end loop;
            end loop;
            --  Endpoint entries have a closed binomial form.
            Ops.Sin_Cos (Beta / 2.0, Sn, Cs);
            for B in 0 .. N - 1 loop
               if B > 0 then
                  Log_Ch := Log_Ch + Ops.Ln (Number (N - B) / Number (B));
               end if;
               declare
                  Want : constant Long_Float :=
                    Ops.Exp
                      (0.5
                       * Log_Ch
                       + Number (N - 1 - B) * Ops.Ln (abs Cs)
                       + Number (B) * Ops.Ln (abs Sn))
                    * (if Sn < 0.0 and then B mod 2 = 1 then -1.0 else 1.0);
               begin
                  Err := Long_Float'Max (Err, abs (Long_Float (D (B)) - Want));
               end;
            end loop;
            Assert (Err < 8192.0 * Eps, "degree 1024 error");
            for X of D.all loop
               Assert (Ops.Is_Finite (Long_Float (X)), "finite");
            end loop;
         end;
      end loop;
   end High_Degree;

   procedure High_Double is new High_Degree (Rd);
   procedure High_Single is new High_Degree (Rs);

   procedure Check_High_Degree (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      High_Double;
      High_Single;
   end Check_High_Degree;

   --  Port of uncertainty_direct_sums_bits_and_zeros.
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
      with function Make (Top : Natural) return S.Complex_Array;
   procedure Uncertainty_Checks;

   procedure Uncertainty_Checks is
      use S;
      Top      : constant := 3;
      Input    : constant S.Complex_Array := Make (Top);
      Eps      : constant Long_Float := Long_Float (S.Real'Epsilon);
      Limit    : constant Long_Float := 128.0 * Eps;
      Sigma    : S.Real_Array (0 .. 2 * Input'Length - 1);
      A        : S.Complex_Array := Input;
      Expected : S.Complex_Array := Input;
      Work     : S.Real_Array (0 .. 56) := [others => 0.0];
      U        : S.Variance_Array (Input'Range) := [others => <>];
      Direct   : S.Variance_Array (Input'Range) := [others => <>];
      Alpha    : constant S.Real := 0.7;
      Beta     : constant S.Real := 1.3;
      Gamma    : constant S.Real := -0.9;
      St       : Error;
   begin
      for I in Sigma'Range loop
         Sigma (I) := S.Real (0.01 * (Number (I) + 1.0));
      end loop;
      S.Rotate (Expected, Top, Alpha, Beta, Gamma, Work, St);
      S.Rotate_U (A, Sigma, Top, Alpha, Beta, Gamma, U, Work, St);
      Assert (St.Kind = Ok, "rotate_u");
      for I in A'Range loop
         Assert
           (A (I).Re = Expected (I).Re and then A (I).Im = Expected (I).Im,
            "same values as rotate");
      end loop;
      for J in Sigma'Range loop
         if not (J mod 2 = 1 and then J / 2 <= Top) then
            declare
               Basis : S.Complex_Array (Input'Range) :=
                 [others => S.G.Complex_Zero];
            begin
               if J mod 2 = 0 then
                  Basis (J / 2).Re := Sigma (J);
               else
                  Basis (J / 2).Im := Sigma (J);
               end if;
               S.Rotate (Basis, Top, Alpha, Beta, Gamma, Work, St);
               for I in Basis'Range loop
                  Direct (I).Re := Direct (I).Re + Basis (I).Re * Basis (I).Re;
                  Direct (I).Im := Direct (I).Im + Basis (I).Im * Basis (I).Im;
                  Direct (I).Covariance :=
                    Direct (I).Covariance + Basis (I).Re * Basis (I).Im;
               end loop;
            end;
         end if;
      end loop;
      for I in U'Range loop
         Assert
           (abs Long_Float (U (I).Re - Direct (I).Re) < Limit
            and then abs Long_Float (U (I).Im - Direct (I).Im) < Limit
            and then abs Long_Float (U (I).Covariance - Direct (I).Covariance)
                     < Limit,
            "variance by direct sums");
      end loop;
      S.Rotate_U (A, [0.0], Top, Alpha, Beta, Gamma, U, Work, St);
      for V of U loop
         Assert
           (V.Re = 0.0 and then V.Im = 0.0 and then V.Covariance = 0.0,
            "zero deviation gives zero variance");
      end loop;
   end Uncertainty_Checks;

   --  Port of the power part of uncertainty_direct_sums_bits_and_zeros.
   generic
      with package S is new Ricemath_Sht.Rotation (<>);
      with function Make (Top : Natural) return S.Complex_Array;
   procedure Power_Uncertainty_Checks;

   procedure Power_Uncertainty_Checks is
      use S;
      Top                 : constant := 3;
      Input               : constant S.Complex_Array := Make (Top);
      Limit               : constant Long_Float :=
        128.0 * Long_Float (S.Real'Epsilon);
      Sigma               : S.Real_Array (0 .. 2 * Input'Length - 1);
      P, Std, Bias, Plain : S.Real_Array (0 .. Top) := [others => 0.0];
      St                  : Error;
   begin
      for I in Sigma'Range loop
         Sigma (I) := S.Real (0.01 * (Number (I) + 1.0));
      end loop;
      S.Power_Spectrum (Input, Top, Plain, St);
      S.Power_Spectrum_U (Input, Sigma, Top, P, Std, Bias, St);
      Assert (St.Kind = Ok, "power_spectrum_u");
      for L in 0 .. Top loop
         declare
            Variance : Long_Float := 0.0;
            Noise    : Long_Float := 0.0;
         begin
            Assert (P (L) = Plain (L), "same values as power_spectrum");
            for M in 0 .. L loop
               declare
                  I      : constant Natural :=
                    M * (2 * Top + 3 - M) / 2 + L - M;
                  Weight : constant Long_Float :=
                    (if M = 0 then 1.0 else 2.0) / Number (2 * L + 1);
                  Sr     : constant Long_Float := Long_Float (Sigma (2 * I));
                  Si     : constant Long_Float :=
                    (if M = 0 then 0.0 else Long_Float (Sigma (2 * I + 1)));
                  Re     : constant Long_Float := Long_Float (Input (I).Re);
                  Im     : constant Long_Float := Long_Float (Input (I).Im);
               begin
                  Variance :=
                    Variance
                    + (2.0 * Weight * Re * Sr)**2
                    + (2.0 * Weight * Im * Si)**2;
                  Noise := Noise + Weight * (Sr * Sr + Si * Si);
               end;
            end loop;
            Assert
              (abs (Long_Float (Std (L)) - Ops.Sqrt (Variance)) < Limit,
               "uncertainty by direct sums");
            Assert (abs (Long_Float (Bias (L)) - Noise) < Limit, "bias");
         end;
      end loop;
      S.Power_Spectrum_U (Input, [0.0], Top, P, Std, Bias, St);
      for L in 0 .. Top loop
         Assert (Std (L) = 0.0 and then Bias (L) = 0.0, "zero deviation");
      end loop;
   end Power_Uncertainty_Checks;

   procedure Unc_Double is new Uncertainty_Checks (Rd, Make_Double);
   procedure Unc_Single is new Uncertainty_Checks (Rs, Make_Single);
   procedure Pow_Double is new Power_Uncertainty_Checks (Rd, Make_Double);
   procedure Pow_Single is new Power_Uncertainty_Checks (Rs, Make_Single);

   procedure Check_Uncertainty (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Unc_Double;
      Unc_Single;
      Pow_Double;
      Pow_Single;
   end Check_Uncertainty;

   --  Port of invalid_inputs_name_arguments_and_preserve_outputs.
   procedure Check_Input_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan       : constant Long_Float := Ops.Not_A_Number;
      Inf       : constant Long_Float := Ops.Infinity;
      A         : Rd.Complex_Array (0 .. 0) := [(Re => 1.0, Im => 0.0)];
      Out_1     : Rd.Real_Array (0 .. 0) := [17.0];
      U         : Rd.Variance_Array (0 .. 0) := [others => <>];
      Bias      : Rd.Real_Array (0 .. 0) := [17.0];
      Std       : Rd.Real_Array (0 .. 0) := [17.0];
      Work      : Rd.Real_Array (0 .. 2) := [others => 0.0];
      None      : Rd.Real_Array (1 .. 0);
      No_U      : Rd.Variance_Array (1 .. 0);
      No_C      : Rd.Complex_Array (1 .. 0);
      St        : Error;
      Bad_Items : constant array (1 .. 3) of Rd.G.Complex :=
        [(Nan, 0.0), (0.0, 1.0), (1.0, Inf)];

      procedure Check_Std (Items : Rd.Real_Array) is
      begin
         Rd.Rotate_U (A, Items, 0, 0.0, 0.0, 0.0, U, Work, St);
         Assert (Name_Of (St) = "std_dev", "rotate_u std_dev");
         Rd.Power_Spectrum_U (A, Items, 0, Out_1, Std, Bias, St);
         Assert (Name_Of (St) = "std_dev", "power_u std_dev");
      end Check_Std;
   begin
      Rd.Wigner_D (Natural'Last, 0.0, Out_1, St);
      Assert (Name_Of (St) = "l", "l");
      Rd.Wigner_D (1, 0.0, Out_1, St);
      Assert (Name_Of (St) = "out", "out");
      Rd.Wigner_D (0, Nan, Out_1, St);
      Assert (Name_Of (St) = "beta", "beta");
      Rd.Rotate (A, Natural'Last, 0.0, 0.0, 0.0, Work, St);
      Assert (Name_Of (St) = "top", "top");
      Rd.Rotate (A, 0, 0.0, 0.0, 0.0, None, St);
      Assert (Name_Of (St) = "scratch", "scratch");
      Rd.Rotate (A, 0, Inf, 0.0, 0.0, Work, St);
      Assert (Name_Of (St) = "alpha", "alpha");
      Rd.Rotate (A, 0, 0.0, Nan, 0.0, Work, St);
      Assert (Name_Of (St) = "beta", "beta");
      Rd.Rotate (A, 0, 0.0, 0.0, -Inf, Work, St);
      Assert (Name_Of (St) = "gamma", "gamma");
      Rd.Rotate (No_C, 0, 0.0, 0.0, 0.0, Work, St);
      Assert (Name_Of (St) = "coefficients", "coefficients");
      Check_Std (None);
      Check_Std ([-1.0]);
      Check_Std ([Nan]);
      Check_Std ([Inf]);
      Check_Std ([0.0, 0.0, 0.0]);
      Rd.Rotate_U (A, [0.0], 0, 0.0, 0.0, 0.0, No_U, Work, St);
      Assert (Name_Of (St) = "uncertainty", "rotate_u uncertainty");
      Rd.Power_Spectrum (A, 0, None, St);
      Assert (Name_Of (St) = "out", "power out");
      Rd.Power_Spectrum_U (A, [0.0], 0, Out_1, None, Bias, St);
      Assert (Name_Of (St) = "uncertainty", "power uncertainty");
      Rd.Power_Spectrum_U (A, [0.0], 0, Out_1, Std, None, St);
      Assert (Name_Of (St) = "noise_bias", "noise_bias");
      for V of Bad_Items loop
         Rd.Power_Spectrum ([V], 0, Out_1, St);
         Assert (Name_Of (St) = "coefficients", "bad coefficient");
      end loop;
      Assert (Out_1 (0) = 17.0, "out unchanged");
      Assert (A (0).Re = 1.0 and then A (0).Im = 0.0, "input unchanged");
   end Check_Input_Rules;

   --  Port of zero_deviation_at_large_finite_coefficient.
   procedure Check_Large (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      P, U, Bias : Rd.Real_Array (0 .. 0) := [0.0];
      St         : Error;
   begin
      Rd.Power_Spectrum_U
        ([(Re => Long_Float'Last, Im => 0.0)], [0.0], 0, P, U, Bias, St);
      Assert (St.Kind = Ok, "large coefficient");
      Assert (U (0) = 0.0 and then Bias (0) = 0.0, "zero deviation");
   end Check_Large;

   --  Port of endpoint_angles_and_broadcast_deviations.
   procedure Check_Endpoints (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Make is new Samples (Rd);
      Top   : constant := 2;
      Input : constant Rd.Complex_Array := Make (Top);
      Work  : Rd.Real_Array (0 .. 30) := [others => 0.0];
      Betas : constant array (1 .. 5) of Long_Float :=
        [0.0,
         3.141_592_653_589_793,
         -3.141_592_653_589_793,
         1.0e-100,
         6.283_185_307_179_586];
      St    : Error;
   begin
      for Beta of Betas loop
         declare
            A : Rd.Complex_Array := Input;
         begin
            Rd.Rotate (A, Top, 0.0, Beta, 0.0, Work, St);
            Rd.Rotate (A, Top, 0.0, -Beta, 0.0, Work, St);
            for I in A'Range loop
               Assert
                 (abs (A (I).Re - Input (I).Re) < 1.0e-13
                  and then abs (A (I).Im - Input (I).Im) < 1.0e-13,
                  "endpoint angle");
            end loop;
         end;
      end loop;
      declare
         Broadcast        : Rd.Complex_Array := Input;
         Repeated         : Rd.Complex_Array := Input;
         U, V             : Rd.Variance_Array (Input'Range) := [others => <>];
         Ones             : constant Rd.Real_Array (0 .. 11) :=
           [others => 0.2];
         P, S, B, Q, R, C : Rd.Real_Array (0 .. Top) := [others => 0.0];
      begin
         Rd.Rotate_U (Broadcast, [0.2], Top, 0.3, 0.7, 0.9, U, Work, St);
         Rd.Rotate_U (Repeated, Ones, Top, 0.3, 0.7, 0.9, V, Work, St);
         for I in U'Range loop
            Assert
              (Broadcast (I) = Repeated (I) and then U (I) = V (I),
               "broadcast deviation");
         end loop;
         Rd.Power_Spectrum_U (Input, [0.2], Top, P, S, B, St);
         Rd.Power_Spectrum_U (Input, Ones, Top, Q, R, C, St);
         for L in 0 .. Top loop
            Assert
              (P (L) = Q (L) and then S (L) = R (L) and then B (L) = C (L),
               "broadcast power");
         end loop;
      end;
   end Check_Endpoints;

   --  Port of fixed_seed_power_monte_carlo.
   procedure Check_Monte_Carlo (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Make is new Samples (Rd);
      type U32 is mod 2**32;
      Top                    : constant := 2;
      A                      : constant Rd.Complex_Array := Make (Top);
      Sigma                  : constant Long_Float := 0.02;
      Trials                 : constant := 50_000;
      P, U, Bias             : Rd.Real_Array (0 .. Top) := [others => 0.0];
      Seed                   : U32 := 17;
      Sum, Squares, Centered : array (0 .. Top) of Long_Float :=
        [others => 0.0];
      St                     : Error;

      function Uniform return Long_Float is
      begin
         Seed := Seed * 1_664_525 + 1_013_904_223;
         return (Long_Float (Seed) + 0.5) / (Long_Float (U32'Last) + 1.0);
      end Uniform;
   begin
      Rd.Power_Spectrum_U (A, [Sigma], Top, P, U, Bias, St);
      for Trial in 1 .. Trials loop
         declare
            Noisy, Opposite : Rd.Complex_Array := A;
            Q, R            : Rd.Real_Array (0 .. Top) := [others => 0.0];
         begin
            for I in A'Range loop
               declare
                  Radius : constant Long_Float :=
                    Ops.Sqrt (-2.0 * Ops.Ln (Uniform)) * Sigma;
                  Sn, Cs : Long_Float;
               begin
                  Ops.Sin_Cos (6.283_185_307_179_586 * Uniform, Sn, Cs);
                  Noisy (I).Re := Noisy (I).Re + Radius * Cs;
                  Opposite (I).Re := Opposite (I).Re - Radius * Cs;
                  if I > Top then
                     Noisy (I).Im := Noisy (I).Im + Radius * Sn;
                     Opposite (I).Im := Opposite (I).Im - Radius * Sn;
                  end if;
               end;
            end loop;
            Rd.Power_Spectrum (Noisy, Top, Q, St);
            Rd.Power_Spectrum (Opposite, Top, R, St);
            for L in 0 .. Top loop
               declare
                  Change : constant Long_Float := Q (L) - P (L);
               begin
                  Sum (L) := Sum (L) + Change;
                  Squares (L) := Squares (L) + Change * Change;
                  Centered (L) := Centered (L) + (Q (L) + R (L)) / 2.0 - P (L);
               end;
            end loop;
         end;
      end loop;
      for L in 0 .. Top loop
         declare
            N        : constant Long_Float := Long_Float (Trials);
            Mean     : constant Long_Float := Sum (L) / N;
            Variance : constant Long_Float := Squares (L) / N - Mean * Mean;
         begin
            Assert
              (abs (Ops.Sqrt (Variance) - U (L))
               < 6.0 * U (L) / Ops.Sqrt (2.0 * N),
               "monte carlo uncertainty");
            Assert
              (abs (Mean - Bias (L)) < 6.0 * U (L) / Ops.Sqrt (N),
               "monte carlo mean");
            Assert
              (abs (Centered (L) / N - Bias (L)) < 0.04 * Bias (L),
               "monte carlo bias");
         end;
      end loop;
   end Check_Monte_Carlo;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht rotation");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Replay'Access, "Fixture replay, both types");
      Register_Routine
        (T, Check_Properties'Access, "Inverse, power and degree locality");
      Register_Routine (T, Check_High_Degree'Access, "Degree 1024 is stable");
      Register_Routine
        (T, Check_Uncertainty'Access, "Direct sums, bits and zeros");
      Register_Routine
        (T, Check_Input_Rules'Access, "Errors name the argument");
      Register_Routine
        (T, Check_Large'Access, "Zero deviation at a large coefficient");
      Register_Routine
        (T, Check_Endpoints'Access, "Endpoint angles and broadcast");
      Register_Routine
        (T, Check_Monte_Carlo'Access, "Fixed seed power Monte Carlo");
   end Register_Tests;

end Rotation_Tests;
