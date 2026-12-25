with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Masked;

package body Masked_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;
   use Fixture_Reader;

   package Md is new Ricemath_Sht.Masked (Long_Float);
   package Ms is new Ricemath_Sht.Masked (Float);

   Fixture_Path : constant String := "tests/fixtures/masked.tsv";

   Pi : constant Long_Float := 3.14159_26535_89793_23846;

   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when others        => "ok");

   function Values (Text : String) return Md.Real_Array is
      Good : Boolean;
      List : constant Row := Replay.Items (Text, Good);
      Item : Md.Real_Array (0 .. Natural (List.Length) - 1);
   begin
      Assert (Good, "list parses");
      for I in Item'Range loop
         Item (I) := Parse (List.Element (I + 1)).Value;
      end loop;
      return Item;
   end Values;

   function Cap_Spectrum
     (Radius, Width : Long_Float; Top : Natural) return Md.Real_Array
   is
      Work   :
        constant Md.Work_Array (0 .. Md.Apodised_Cap_Work_Len (Top) - 1) :=
          [others => 0.0];
      Result : Md.Real_Array (0 .. Top) := [others => 0.0];
      St     : Error;
   begin
      Md.Apodised_Cap_Spectrum (Radius, Width, Top, Work, Result, St);
      Assert (St.Kind = Ok, "cap spectrum status");
      return Result;
   end Cap_Spectrum;

   procedure Check_Cap_Spectrum (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Result : constant Read_Result := Read (Fixture_Path);
      Seen   : Natural := 0;
   begin
      Assert (Result.Ok, "masked.tsv reads");
      for Fields of Result.Data.Rows loop
         if Fields (1) = "mask_w" then
            declare
               Parts : constant Row := Split (Fields (2), ';');
               Want  : constant Md.Real_Array := Values (Fields (4));
               Got   : constant Md.Real_Array :=
                 Cap_Spectrum
                   (Parse (Parts (1)).Value,
                    Parse (Parts (2)).Value,
                    Natural'Value (Parts (3)));
            begin
               Assert (Got'Length = Want'Length, "length");
               for I in Got'Range loop
                  Assert (abs (Got (I) - Want (I)) <= 1.0e-10, "mask_w");
               end loop;
               Seen := Seen + 1;
            end;
         end if;
      end loop;
      Assert (Seen = 4, "4 mask_w rows");
   end Check_Cap_Spectrum;

   generic
      with package S is new Ricemath_Sht.Masked (<>);
      Tol : Long_Float;
   procedure Coupling_For;

   procedure Coupling_For is
      Result : constant Read_Result := Read (Fixture_Path);
      Seen   : Natural := 0;
   begin
      Assert (Result.Ok, "masked.tsv reads");
      for Fields of Result.Data.Rows loop
         if Fields (1) = "mask_m" then
            declare
               Parts : constant Row := Split (Fields (2), ';');
               Top   : constant Natural := Natural'Value (Parts (1));
               Good  : Boolean;
               Wl    : constant Row := Replay.Items (Parts (2), Good);
               Want  : constant Row := Replay.Items (Fields (4), Good);
               W     : S.Real_Array (0 .. Natural (Wl.Length) - 1);
               Got   : S.Real_Array (0 .. Natural (Want.Length) - 1);
               St    : Error;
            begin
               for I in W'Range loop
                  W (I) := S.Real (Parse (Wl.Element (I + 1)).Value);
               end loop;
               S.Mask_Coupling (W, Top, Got, St);
               Assert (St.Kind = Ok, "coupling status");
               for I in Got'Range loop
                  Assert
                    (abs (Long_Float (Got (I))
                          - Parse (Want.Element (I + 1)).Value)
                     <= Tol,
                     "mask_m");
               end loop;
               Seen := Seen + 1;
            end;
         end if;
      end loop;
      Assert (Seen = 3, "3 mask_m rows");
   end Coupling_For;

   procedure Coupling_Double is new Coupling_For (Md, 1.0e-12);
   procedure Coupling_Single is new Coupling_For (Ms, 1.0e-5);

   procedure Check_Coupling (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Coupling_Double;
      Coupling_Single;
   end Check_Coupling;

   procedure Check_Solve (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Result : constant Read_Result := Read (Fixture_Path);
      Seen   : Natural := 0;
   begin
      Assert (Result.Ok, "masked.tsv reads");
      for Fields of Result.Data.Rows loop
         if Fields (1) = "mask_solve" then
            declare
               Parts : constant Row := Split (Fields (2), ';');
               N     : constant Natural := Natural'Value (Parts (1));
               K     : constant Md.Real_Array := Values (Parts (2));
               C     : constant Md.Real_Array := Values (Parts (3));
               Want  : constant Md.Real_Array := Values (Fields (4));
               Work  : Md.Work_Array (0 .. Md.Decouple_Work_Len (N) - 1) :=
                 [others => 0.0];
               Got   : Md.Real_Array (0 .. N - 1) := [others => 0.0];
               Zero  : constant Md.Real_Array (0 .. N - 1) := [others => 0.0];
               Unc   : Md.Real_Array (0 .. N - 1) := [others => 1.0];
               St    : Error;
            begin
               Md.Decouple (K, N, C, Work, Got, St);
               Assert (St.Kind = Ok, "solve status");
               for I in Got'Range loop
                  Assert (abs (Got (I) - Want (I)) <= 1.0e-13, "mask_solve");
               end loop;
               Md.Decouple_U (K, N, C, Zero, Work, Got, Unc, St);
               Assert (St.Kind = Ok, "solve_u status");
               for I in Unc'Range loop
                  Assert (Unc (I) = 0.0, "zero deviation, zero uncertainty");
               end loop;
               Seen := Seen + 1;
            end;
         end if;
      end loop;
      Assert (Seen = 3, "3 mask_solve rows");
   end Check_Solve;

   procedure Check_Unit_Matrix (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Top : constant := 12;
      W   : Md.Real_Array (0 .. 2 * Top) := [others => 0.0];
      M   : Md.Real_Array (0 .. (Top + 1) * (Top + 1) - 1) := [others => 0.0];
      St  : Error;
   begin
      W (0) := 4.0 * Pi;
      Md.Mask_Coupling (W, Top, M, St);
      Assert (St.Kind = Ok, "status");
      for L1 in 0 .. Top loop
         for L2 in 0 .. Top loop
            Assert
              (abs (M (L1 * (Top + 1) + L2) - (if L1 = L2 then 1.0 else 0.0))
               <= 1.0e-11,
               "unit matrix");
         end loop;
      end loop;
   end Check_Unit_Matrix;

   procedure Check_Binning (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      M   : Md.Real_Array (0 .. 15);
      One : Md.Real_Array (0 .. 0);
      Two : Md.Real_Array (0 .. 1);
      V   : Long_Float;
      St  : Error;
   begin
      for I in M'Range loop
         M (I) := Long_Float (I);
      end loop;
      Md.Bin_Matrix (M, 3, [0, 4], One, St);
      Assert (St.Kind = Ok and then One (0) = 30.0, "bin matrix");
      Md.Bin_Spectrum ([1.0, 2.0, 3.0, 6.0], [0, 2, 4], Two, St);
      Assert
        (St.Kind = Ok and then Two (0) = 1.5 and then Two (1) = 4.5,
         "bin spectrum");
      Md.Apodised_Cap (0.0, 1.0, 0.5, V, St);
      Assert (St.Kind = Ok and then V = 1.0, "cap inside");
   end Check_Binning;

   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      M     : Md.Real_Array (0 .. 3) := [others => 0.0];
      K     : constant Md.Real_Array (0 .. 0) := [0.0];
      One   : Md.Real_Array (0 .. 0) := [0.0];
      Other : Md.Real_Array (0 .. 0) := [0.0];
      Two   : Md.Real_Array (0 .. 1) := [others => 0.0];
      Work  : Md.Work_Array (0 .. 1) := [others => 0.0];
      None  : Md.Work_Array (1 .. 0);
      Empty : Md.Real_Array (1 .. 0);
      Void  : Md.Real_Array (1 .. 0);
      V     : Long_Float;
      St    : Error;
   begin
      Md.Mask_Coupling ([1.0], 1024, M, St);
      Assert (Name_Of (St) = "top", "top");
      Md.Mask_Coupling ([1.0, -1.0], 1, M, St);
      Assert (Name_Of (St) = "w", "w");
      Md.Mask_Coupling ([1.0], 1, M (0 .. 2), St);
      Assert (St.Kind = Length and then Name_Of (St) = "out", "out");
      Md.Bin_Matrix (M, 1, [1, 1], One, St);
      Assert (Name_Of (St) = "edges", "edges");
      Md.Bin_Spectrum ([1.0, 2.0], [0, 3], One, St);
      Assert (Name_Of (St) = "edges", "edges of spectrum");
      Md.Decouple (K, 0, Empty, None, Void, St);
      Assert (Name_Of (St) = "n", "n");
      Md.Decouple_U (K, 1, [1.0], [-1.0], Work, One, Other, St);
      Assert (Name_Of (St) = "std_dev", "std_dev");
      Md.Decouple (K, 1, [1.0], Work, One, St);
      Assert (Name_Of (St) = "k", "singular k");
      Md.Apodised_Cap (-0.1, 1.0, 0.5, V, St);
      Assert (Name_Of (St) = "theta", "theta");
      Md.Apodised_Cap_Spectrum (1.0, 0.5, 2047, None, Two, St);
      Assert (Name_Of (St) = "top", "cap top");
   end Check_Invalid;

   --  The values printed in the examples of docs/ada.md.
   procedure Check_Page_Values (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      W  : constant Md.Real_Array (0 .. 2) := [4.0 * Pi, 0.0, 0.0];
      M  : Md.Real_Array (0 .. 3) := [others => 0.0];
      V  : Long_Float;
      St : Error;
   begin
      Md.Mask_Coupling (W, 1, M, St);
      Assert (St.Kind = Ok, "page status");
      Assert
        (abs (M (0) - 1.0) < 1.0e-14
         and then abs (M (3) - 1.0) < 1.0e-14
         and then abs M (1) < 1.0e-14,
         "page coupling");
      Md.Apodised_Cap (0.75, 1.0, 0.5, V, St);
      Assert (abs (V - 0.5) < 1.0e-14, "page cap");
      declare
         Bins : Md.Real_Array (0 .. 1) := [others => 0.0];
         Work : Md.Work_Array (0 .. 7) := [others => 0.0];
         Unc  : Md.Real_Array (0 .. 1) := [others => 0.0];
         Void : constant Md.Work_Array (1 .. 0) := [];
      begin
         Md.Decouple ([2.0, 0.0, 0.0, 4.0], 2, [2.0, 8.0], Work, Bins, St);
         Assert (Bins (0) = 1.0 and then Bins (1) = 2.0, "page decouple");
         Md.Decouple_U
           ([2.0, 0.0, 0.0, 4.0],
            2,
            [2.0, 8.0],
            [1.0, 2.0],
            Work,
            Bins,
            Unc,
            St);
         Assert (Unc (0) = 0.5 and then Unc (1) = 0.5, "page decouple_u");
         Md.Apodised_Cap_Spectrum (1.0, 0.5, 2047, Void, Bins, St);
         Assert
           (Message (St) = "top: must be at most 2046",
            "page error " & Message (St));
      end;
   end Check_Page_Values;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht masked sky");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Cap_Spectrum'Access, "Cap spectrum replay");
      Register_Routine
        (T, Check_Coupling'Access, "Coupling replay, both types");
      Register_Routine (T, Check_Solve'Access, "Solve replay and uncertainty");
      Register_Routine
        (T, Check_Unit_Matrix'Access, "Mask 1 gives unit matrix");
      Register_Routine (T, Check_Binning'Access, "Binning");
      Register_Routine
        (T, Check_Page_Values'Access, "Values of the page examples");
      Register_Routine (T, Check_Invalid'Access, "Errors name the argument");
   end Register_Tests;

end Masked_Tests;
