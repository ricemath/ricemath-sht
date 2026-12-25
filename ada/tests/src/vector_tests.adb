with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Vector;

package body Vector_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;
   use Fixture_Reader;

   package Vd is new Ricemath_Sht.Vector (Long_Float);
   package Vs is new Ricemath_Sht.Vector (Float);

   Fixture_Path : constant String := "tests/fixtures/vector.tsv";

   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when others        => "ok");

   function Scalar_Len (Top : Natural) return Natural
   is ((Top + 1) * (Top + 2) / 2);

   generic
      with package V is new Ricemath_Sht.Vector (<>);
   function Unit (Top, L, M : Natural) return V.Complex_Array;

   function Unit (Top, L, M : Natural) return V.Complex_Array is
      Result : V.Complex_Array (0 .. Scalar_Len (Top) - 1) :=
        [others => (Re => 0.0, Im => 0.0)];
   begin
      Result (M * (2 * Top + 3 - M) / 2 + L - M).Re := 1.0;
      return Result;
   end Unit;

   function Tolerance (E : Long_Float) return Long_Float
   is (4096.0 * E);

   --  The numbers of a row field with commas.
   function Want_Of (Text : String) return Row is
      Good : Boolean;
      List : constant Row := Replay.Items (Text, Good);
   begin
      Assert (Good, "list parses");
      return List;
   end Want_Of;

   generic
      with package V is new Ricemath_Sht.Vector (<>);
   procedure Fixtures_For;

   procedure Fixtures_For is
      function Make is new Unit (V);
      Tol       : constant Long_Float :=
        Tolerance (Long_Float (V.Value'Epsilon));
      Result    : constant Read_Result := Read (Fixture_Path);
      Grads     : Natural := 0;
      Smooth    : Natural := 0;
      Curl_Want : Row;
   begin
      Assert (Result.Ok, "vector.tsv reads");
      for Fields of Result.Data.Rows loop
         declare
            Kind : constant String := Fields (1);
            P    : constant Row := Split (Fields (2), ';');
            L    : constant Natural := Natural'Value (P (1));
            Want : constant Row := Want_Of (Fields (4));
         begin
            if Kind = "vector_gradient" or else Kind = "vector_curl" then
               declare
                  M      : constant Natural := Natural'Value (P (2));
                  N      : constant Natural := Natural'Value (P (3));
                  Radius : constant V.Value := V.Value (Parse (P (4)).Value);
                  Pixels : constant Natural := 12 * N * N;
                  A      : constant V.Complex_Array := Make (L, L, M);
                  Zero   : constant V.Complex_Array (A'Range) :=
                    [others => (Re => 0.0, Im => 0.0)];
                  North  : V.Real_Array (0 .. Pixels - 1) := [others => 0.0];
                  East   : V.Real_Array (0 .. Pixels - 1) := [others => 0.0];
                  Work   :
                    V.Complex_Array (0 .. V.Vector_Work_Len (L, N) - 1) :=
                      [others => (Re => 0.0, Im => 0.0)];
                  Scr    : V.Real_Array (0 .. V.Sp.Spin_Scratch_Len (L) - 1) :=
                    [others => 0.0];
                  St     : Error;
               begin
                  if Kind = "vector_gradient" then
                     V.Gradient_Field
                       (A, L, Radius, N, North, East, Work, Scr, St);
                  else
                     V.Vector_Synthesis
                       (Zero, A, L, Radius, N, North, East, Work, Scr, St);
                  end if;
                  Assert (St.Kind = Ok, Kind & " status");
                  Assert (Natural (Want.Length) = 2 * Pixels, "length");
                  for K in 0 .. Pixels - 1 loop
                     Assert
                       (abs (Long_Float (North (K))
                             - Parse (Want.Element (K + 1)).Value)
                        < Tol,
                        Kind & " north");
                     Assert
                       (abs (Long_Float (East (K))
                             - Parse (Want.Element (Pixels + K + 1)).Value)
                        < Tol,
                        Kind & " east");
                  end loop;
                  Grads := Grads + 1;
               end;
            elsif Kind = "smooth_factor" then
               declare
                  A  : V.Complex_Array := Make (L, L, 0);
                  St : Error;
               begin
                  V.Gaussian_Smooth
                    (A,
                     L,
                     V.Value (Parse (P (2)).Value),
                     V.Value (Parse (P (3)).Value),
                     St);
                  Assert (St.Kind = Ok, "smooth status");
                  Assert
                    (abs (Long_Float (A (L).Re) - Parse (Fields (4)).Value)
                     < Tol,
                     "smooth factor");
                  Smooth := Smooth + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Grads = 10, "5 gradient and 5 curl rows");
      Assert (Smooth = 12, "12 smooth rows");
      pragma Unreferenced (Curl_Want);
   end Fixtures_For;

   procedure Fixtures_Double is new Fixtures_For (Vd);
   procedure Fixtures_Single is new Fixtures_For (Vs);

   procedure Check_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Fixtures_Double;
      Fixtures_Single;
   end Check_Fixtures;

   procedure Check_Laplacian (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Make is new Unit (Vd);
      Result : constant Read_Result := Read (Fixture_Path);
      Seen   : Natural := 0;
   begin
      Assert (Result.Ok, "vector.tsv reads");
      for Fields of Result.Data.Rows loop
         if Fields (1) = "laplacian_scalar" then
            declare
               P      : constant Row := Split (Fields (2), ';');
               L      : constant Natural := Natural'Value (P (1));
               M      : constant Natural := Natural'Value (P (2));
               Radius : constant Long_Float := Parse (P (4)).Value;
               A      : Vd.Complex_Array := Make (L, L, M);
               At_L   : constant Natural := M * (2 * L + 3 - M) / 2 + L - M;
               Want   : constant Long_Float :=
                 -Long_Float (L * (L + 1)) / (Radius * Radius);
               St     : Error;
            begin
               Vd.Laplacian (A, L, Radius, St);
               Assert (St.Kind = Ok, "laplacian status");
               Assert (abs (A (At_L).Re - Want) <= 1.0e-14, "eigenvalue");
               if L > 0 then
                  Vd.Inverse_Laplacian (A, L, Radius, St);
                  Assert (abs (A (At_L).Re - 1.0) <= 1.0e-14, "inverse");
               end if;
               Seen := Seen + 1;
            end;
         end if;
      end loop;
      Assert (Seen = 5, "5 laplacian rows");
   end Check_Laplacian;

   procedure Check_Round_Trip (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Make is new Unit (Vd);
      Top    : constant := 3;
      N      : constant := 8;
      Pixels : constant := 12 * N * N;
      G      : constant Vd.Complex_Array := Make (Top, 2, 1);
      C      : constant Vd.Complex_Array := Make (Top, 3, 2);
      North  : Vd.Real_Array (0 .. Pixels - 1) := [others => 0.0];
      East   : Vd.Real_Array (0 .. Pixels - 1) := [others => 0.0];
      Work   : Vd.Complex_Array (0 .. Vd.Vector_Work_Len (Top, N) - 1) :=
        [others => (Re => 0.0, Im => 0.0)];
      Scr    : Vd.Real_Array (0 .. Vd.Sp.Spin_Scratch_Len (Top) - 1) :=
        [others => 0.0];
      G2     : Vd.Complex_Array (G'Range) :=
        [others => (Re => 0.0, Im => 0.0)];
      C2     : Vd.Complex_Array (G'Range) :=
        [others => (Re => 0.0, Im => 0.0)];
      Div    : Vd.Complex_Array (G'Range) :=
        [others => (Re => 0.0, Im => 0.0)];
      St     : Error;
   begin
      Vd.Vector_Synthesis (G, C, Top, 1.5, N, North, East, Work, Scr, St);
      Assert (St.Kind = Ok, "synthesis");
      Vd.Vector_Analysis (North, East, N, Top, 1.5, 8, G2, C2, Work, Scr, St);
      Assert (St.Kind = Ok, "analysis");
      for I in G'Range loop
         Assert (abs (G2 (I).Re - G (I).Re) <= 1.0e-4, "gradient part");
         Assert (abs (C2 (I).Re - C (I).Re) <= 1.0e-4, "curl part");
      end loop;
      Vd.Divergence (North, East, N, Top, 1.5, 8, Div, Work, Scr, St);
      Assert (St.Kind = Ok, "divergence");
      Vd.Vertical_Curl (North, East, N, Top, 1.5, 8, Div, Work, Scr, St);
      Assert (St.Kind = Ok, "vertical curl");
   end Check_Round_Trip;

   procedure Check_Uncertainty (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Make is new Unit (Vd);
      Top : constant := 2;
      A   : Vd.Complex_Array := Make (Top, 2, 1);
      U   : Vd.Variance_Array (A'Range) := [others => Vd.Sp.G.Variance_Zero];
      I   : constant Natural := 1 * (2 * Top + 3 - 1) / 2 + 2 - 1;
      F   : constant Long_Float := -6.0 / 4.0;
      St  : Error;
   begin
      Vd.Laplacian_U (A, [0.5], Top, 2.0, U, St);
      Assert (St.Kind = Ok, "status");
      Assert (abs (U (I).Re - 0.25 * F * F) <= 1.0e-14, "variance");
   end Check_Uncertainty;

   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A     : Vd.Complex_Array (0 .. 2) := [others => (Re => 0.0, Im => 0.0)];
      North : Vd.Real_Array (0 .. 11) := [others => 0.0];
      East  : Vd.Real_Array (0 .. 11) := [others => 0.0];
      Work  : Vd.Complex_Array (0 .. Vd.Vector_Work_Len (1, 1) - 1) :=
        [others => (Re => 0.0, Im => 0.0)];
      Scr   : Vd.Real_Array (0 .. Vd.Sp.Spin_Scratch_Len (1) - 1) :=
        [others => 0.0];
      U     : Vd.Variance_Array (0 .. 2) := [others => Vd.Sp.G.Variance_Zero];
      St    : Error;
   begin
      Vd.Gradient_Field (A, 1, 1.0, 1, North, East, Work, Scr, St);
      Assert (St.Kind = Ok, "valid call");
      Vd.Gradient_Field (A, 5000, 1.0, 1, North, East, Work, Scr, St);
      Assert (Name_Of (St) = "top", "top");
      Vd.Gradient_Field (A, 1, 0.0, 1, North, East, Work, Scr, St);
      Assert (Name_Of (St) = "radius", "radius");
      Vd.Gradient_Field (A, 1, 1.0, 0, North, East, Work, Scr, St);
      Assert (Name_Of (St) = "n_side", "n_side");
      Vd.Gradient_Field (A, 2, 1.0, 1, North, East, Work, Scr, St);
      Assert (Name_Of (St) = "gradient", "gradient");
      Vd.Gaussian_Smooth (A, 1, 1.0, -1.0, St);
      Assert (Name_Of (St) = "sigma", "sigma");
      Vd.Laplacian_U (A, [1.0, 2.0], 1, 1.0, U, St);
      Assert (Name_Of (St) = "std_dev", "std_dev");
   end Check_Invalid;

   --  The values printed in the examples of docs/ada.md.
   procedure Check_Page_Values (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Make is new Unit (Vd);
      Top   : constant := 1;
      N     : constant := 2;
      A     : Vd.Complex_Array := Make (Top, 1, 0);
      A2    : Vd.Complex_Array := Make (Top, 1, 0);
      U     : Vd.Variance_Array (A'Range) := [others => Vd.Sp.G.Variance_Zero];
      North : Vd.Real_Array (0 .. 47) := [others => 0.0];
      East  : Vd.Real_Array (0 .. 47) := [others => 0.0];
      Short : constant Vd.Real_Array (0 .. 11) := [others => 0.0];
      Work  : Vd.Complex_Array (0 .. Vd.Vector_Work_Len (Top, N) - 1) :=
        [others => (Re => 0.0, Im => 0.0)];
      Scr   : Vd.Real_Array (0 .. Vd.Sp.Spin_Scratch_Len (Top) - 1) :=
        [others => 0.0];
      St    : Error;
   begin
      Vd.Laplacian (A, Top, 2.0, St);
      Assert (abs (A (1).Re + 0.5) < 5.0e-11, "page laplacian");
      A := Make (Top, 1, 0);
      Vd.Inverse_Laplacian (A, Top, 2.0, St);
      Assert (abs (A (1).Re + 2.0) < 5.0e-11, "page inverse");
      A := Make (Top, 1, 0);
      Vd.Gaussian_Smooth (A, Top, 1.0, 1.0, St);
      Assert (abs (A (1).Re - 0.3678794412) < 5.0e-11, "page smooth");
      A := Make (Top, 1, 0);
      Vd.Laplacian_U (A, [0.5], Top, 2.0, U, St);
      Assert (abs (U (1).Re - 0.0625) < 5.0e-11, "page laplacian_u");
      A := Make (Top, 1, 0);
      Vd.Inverse_Laplacian_U (A, [0.5], Top, 2.0, U, St);
      Assert (abs (U (1).Re - 1.0) < 5.0e-11, "page inverse_u");
      A := Make (Top, 1, 0);
      Vd.Gaussian_Smooth_U (A, [0.5], Top, 1.0, 1.0, U, St);
      Assert (abs (U (1).Re - 0.0338338208) < 5.0e-11, "page smooth_u");
      A := Make (Top, 1, 0);
      Vd.Gradient_Field (A, Top, 1.5, N, North, East, Work, Scr, St);
      Assert (abs (North (0) - 0.1301808516) < 5.0e-11, "page gradient");
      Vd.Gradient_Field (A, Top, 0.0, N, North, East, Work, Scr, St);
      Assert
        (Message (St) = "radius: must be finite and positive", "page error");
      Vd.Divergence (Short, Short, N, Top, 1.5, 8, A, Work, Scr, St);
      Assert
        (Message (St) = "north: length 12, expected 48",
         "page divergence error");
      Assert (Vd.Vector_Work_Len (1, 2) = 104, "page work length");
      Vd.Vector_Analysis (Short, Short, N, Top, 1.5, 8, A, A2, Work, Scr, St);
      Assert
        (Message (St) = "north: length 12, expected 48",
         "page analysis error");
   end Check_Page_Values;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht vector fields");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Check_Fixtures'Access, "Fixture replay, both types");
      Register_Routine (T, Check_Laplacian'Access, "Laplacian eigenvalue");
      Register_Routine (T, Check_Round_Trip'Access, "Analysis returns parts");
      Register_Routine (T, Check_Uncertainty'Access, "Uncertainty scales");
      Register_Routine
        (T, Check_Page_Values'Access, "Values of the page examples");
      Register_Routine (T, Check_Invalid'Access, "Errors name the argument");
   end Register_Tests;

end Vector_Tests;
