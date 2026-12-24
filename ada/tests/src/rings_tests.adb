with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Rings_Api;
with Ricemath_Sht.Float_Ops;

package body Rings_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;

   package Rd is new Ricemath_Sht.Rings_Api (Long_Float);
   package Rs is new Ricemath_Sht.Rings_Api (Float);
   package Ops is new Ricemath_Sht.Float_Ops (Long_Float);

   use type Rd.Real_Array;

   function Arg (Row : Replay.Fixture_Row; I : Positive) return String
   is (Row.Args.Element (I));

   --  The name of the argument that an error names.
   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when others        => "other");

   function Family_Of (Name : String) return Ring_Family
   is (if Name = "clenshaw_curtis"
       then Clenshaw_Curtis
       elsif Name = "fejer"
       then Fejer
       elsif Name = "driscoll_healy"
       then Driscoll_Healy
       else Gauss_Legendre);

   --  The replay with the tolerance of the Rust replays: 64 epsilon times
   --  the scale for ring_weights and 8 epsilon for gauss_legendre_rings.
   generic
      with package S is new Ricemath_Sht.Rings_Api (<>);
   procedure Replay_For;

   procedure Replay_For is
      Eps   : constant Long_Float := Long_Float (S.Real'Epsilon);
      Rows  : constant Replay.Rows_Result := Replay.Rows ("ring_weights");
      Gauss : constant Replay.Rows_Result :=
        Replay.Rows ("gauss_legendre_rings");
      St    : Error;
   begin
      Assert (Rows.Ok and Gauss.Ok, "fixture rows of the ring functions");
      Assert (Natural (Rows.Items.Length) = 12, "12 ring_weights rows");
      for Row of Rows.Items loop
         declare
            N    : constant Natural := Natural'Value (Arg (Row, 2));
            Z, W : S.Real_Array (0 .. N - 1) := [others => 0.0];
            Good : Boolean;
            Want : constant Fixture_Reader.Field_Vectors.Vector :=
              Replay.Items (Row.Value.Element (1), Good);
         begin
            Assert (Good and then Natural (Want.Length) = N, "row length");
            S.Ring_Weights
              ((Family_Of (Arg (Row, 1)), N), Z, W, St);
            Assert (St.Kind = Ok, "ring_weights row " & Arg (Row, 1));
            for I in 0 .. N - 1 loop
               Assert
                 (Replay.Within
                    (Long_Float (W (I)),
                     Fixture_Reader.Parse (Want.Element (I + 1)).Value,
                     64.0 * Eps,
                     Replay.Scale_Of (Row)),
                  "weight " & Arg (Row, 1) & Natural'Image (N)
                  & Natural'Image (I));
            end loop;
         end;
      end loop;
      for Row of Gauss.Items loop
         declare
            N    : constant Natural := Natural'Value (Arg (Row, 1));
            Z, W : S.Real_Array (0 .. N - 1) := [others => 0.0];
            Good : Boolean;
            Want : constant Fixture_Reader.Field_Vectors.Vector :=
              Replay.Items (Row.Value.Element (1), Good);
         begin
            Assert (Good and then Natural (Want.Length) = 2 * N, "row length");
            S.Q.Gauss_Legendre_Rings (Z, W, St);
            Assert (St.Kind = Ok, "gauss row");
            for I in 0 .. N - 1 loop
               Assert
                 (abs
                    (Long_Float (Z (I))
                     - Fixture_Reader.Parse (Want.Element (I + 1)).Value)
                  <= 8.0 * Eps,
                  "cosine" & Natural'Image (N) & Natural'Image (I));
               Assert
                 (abs
                    (Long_Float (W (I))
                     - Fixture_Reader.Parse (Want.Element (N + I + 1)).Value)
                  <= 8.0 * Eps,
                  "weight" & Natural'Image (N) & Natural'Image (I));
            end loop;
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

   --  Port of unlisted_sizes_integrate_polynomials_and_order_nodes.
   generic
      with package S is new Ricemath_Sht.Rings_Api (<>);
   procedure Properties_For;

   procedure Properties_For is
      use type S.Real;
      Eps   : constant Long_Float := Long_Float (S.Real'Epsilon);
      Sizes : constant array (1 .. 8) of Natural :=
        [2, 4, 5, 7, 10, 17, 32, 65];
      St    : Error;
   begin
      for N of Sizes loop
         for Family in Clenshaw_Curtis .. Driscoll_Healy loop
            declare
               Z, W : S.Real_Array (0 .. N - 1) := [others => 0.0];
               Nf   : constant Long_Float := Long_Float (N);
            begin
               S.Ring_Weights ((Family, N), Z, W, St);
               Assert (St.Kind = Ok, "ring_weights ok");
               for J in 0 .. N - 1 loop
                  declare
                     Jf   : constant Long_Float := Long_Float (J);
                     Turn : constant Long_Float :=
                       (case Family is
                          when Clenshaw_Curtis => Jf / (Nf - 1.0),
                          when Fejer => (Jf + 0.5) / Nf,
                          when others => Jf / Nf);
                  begin
                     Assert (W (J) >= 0.0, "weight not negative");
                     if J > 0 then
                        Assert (Z (J - 1) > Z (J), "cosines decrease");
                     end if;
                     Assert
                       (abs
                          (Long_Float (Z (J))
                           - Ops.Cos (3.141592653589793 * Turn))
                        < 8.0 * Eps,
                        "node cosine");
                  end;
               end loop;
               for Degree in 0 .. N - 1 loop
                  declare
                     Got  : Long_Float := 0.0;
                     Want : constant Long_Float :=
                       (if Degree mod 2 = 0
                        then 2.0 / Long_Float (Degree + 1)
                        else 0.0);
                  begin
                     for J in 0 .. N - 1 loop
                        Got :=
                          Got
                          + Long_Float (W (J))
                            * Long_Float (Z (J)) ** Degree;
                     end loop;
                     Assert
                       (abs (Got - Want) < 64.0 * Eps,
                        "polynomial moment" & Natural'Image (N)
                        & Natural'Image (Degree));
                  end;
               end loop;
            end;
         end loop;
      end loop;
   end Properties_For;

   procedure Properties_Double is new Properties_For (Rd);
   procedure Properties_Single is new Properties_For (Rs);

   procedure Check_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Properties_Double;
      Properties_Single;
   end Check_Properties;

   --  Ports of ring_errors_name_arguments_and_preserve_buffers and
   --  input_rules.
   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      St : Error;
      Bad : constant array (1 .. 5) of Rings :=
        [(Clenshaw_Curtis, 0),
         (Clenshaw_Curtis, 1),
         (Fejer, 0),
         (Driscoll_Healy, 65536),
         (Driscoll_Healy, Natural'Last)];
   begin
      for Item of Bad loop
         declare
            Z : Rd.Real_Array (0 .. 1) := [7.0, 7.0];
            W : Rd.Real_Array (0 .. 1) := [8.0, 8.0];
         begin
            Rd.Ring_Weights (Item, Z, W, St);
            Assert (Name_Of (St) = "rings", "rings named");
            Assert (Z = [7.0, 7.0] and then W = [8.0, 8.0], "unchanged");
         end;
      end loop;
      for Family in Clenshaw_Curtis .. Driscoll_Healy loop
         declare
            Z3 : Rd.Real_Array (0 .. 2) := [others => 0.0];
            W3 : Rd.Real_Array (0 .. 2) := [others => 0.0];
            Z4 : Rd.Real_Array (0 .. 3) := [others => 0.0];
            W4 : Rd.Real_Array (0 .. 3) := [others => 0.0];
         begin
            Rd.Ring_Weights ((Family, 4), Z3, W4, St);
            Assert (Name_Of (St) = "cosines", "cosines length");
            Rd.Ring_Weights ((Family, 4), Z4, W3, St);
            Assert (Name_Of (St) = "weights", "weights length");
         end;
      end loop;
      declare
         Empty : Rd.Real_Array (1 .. 0);
         Z2    : Rd.Real_Array (0 .. 1) := [others => 0.0];
         W3    : Rd.Real_Array (0 .. 2) := [others => 0.0];
         E2    : Rd.Real_Array (1 .. 0);
      begin
         Rd.Q.Gauss_Legendre_Rings (Empty, E2, St);
         Assert (Name_Of (St) = "cosines", "empty gauss");
         Rd.Q.Gauss_Legendre_Rings (Z2, W3, St);
         Assert (Name_Of (St) = "weights", "gauss weights length");
      end;
   end Check_Errors;

   --  Port of the_weights_of_a_large_grid_have_the_sum_2.
   procedure Check_Large (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      N      : constant := 4097;
      Z, W   : Rd.Real_Array (0 .. N - 1) := [others => 0.0];
      Sum    : Long_Float := 0.0;
      Second : Long_Float := 0.0;
      St     : Error;
   begin
      Rd.Q.Gauss_Legendre_Rings (Z, W, St);
      Assert (St.Kind = Ok, "large grid");
      for I in Z'Range loop
         Sum := Sum + W (I);
         Second := Second + Z (I) * Z (I) * W (I);
         if I > 0 then
            Assert (Z (I - 1) > Z (I), "order");
         end if;
      end loop;
      Assert (abs (Sum - 2.0) < 1.0e-11, "weights sum");
      Assert (abs (Second - 2.0 / 3.0) < 1.0e-11, "second moment");
   end Check_Large;

   --  Port of the doc example: Clenshaw-Curtis with 3 rings.
   procedure Check_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Z, W : Rd.Real_Array (0 .. 2) := [others => 0.0];
      St   : Error;
   begin
      Rd.Ring_Weights ((Clenshaw_Curtis, 3), Z, W, St);
      Assert (St.Kind = Ok, "example");
      Assert (Z (0) = 1.0 and then Z (2) = -1.0, "poles");
      Assert (abs (W (1) - 4.0 / 3.0) < 1.0e-15, "middle weight");
   end Check_Example;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht rings");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Replay'Access, "Fixture replay, both types");
      Register_Routine
        (T, Check_Properties'Access, "Rings integrate polynomials");
      Register_Routine
        (T, Check_Errors'Access, "Errors name the argument");
      Register_Routine (T, Check_Large'Access, "Large Gauss grid");
      Register_Routine (T, Check_Example'Access, "Doc example");
   end Register_Tests;

end Rings_Tests;
