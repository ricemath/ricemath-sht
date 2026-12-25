with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Wigner_3J;

package body Wigner_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;
   use Fixture_Reader;

   package Wd is new Ricemath_Sht.Wigner_3J (Long_Float);
   package Ws is new Ricemath_Sht.Wigner_3J (Float);

   Fixture_Path : constant String := "tests/fixtures/wigner.tsv";

   type Six is array (1 .. 6) of Integer;

   --  Six integers, or zeros when the field has another count (w3j_all).
   function Ints (Text : String) return Six is
      Parts  : constant Row := Split (Text, ';');
      Result : Six := [others => 0];
   begin
      if Natural (Parts.Length) /= Natural (Result'Length) then
         return Result;
      end if;
      for I in Result'Range loop
         Result (I) := Integer'Value (Parts.Element (I));
      end loop;
      return Result;
   end Ints;

   --  The value of a text like +3/91: the sign times the square root.
   function Exact (Text : String) return Long_Float is
      Slash : Natural := 0;
   begin
      for I in Text'Range loop
         if Text (I) = '/' then
            Slash := I;
         end if;
      end loop;
      declare
         Top    : constant Long_Float :=
           Long_Float'Value (Text (Text'First + 1 .. Slash - 1));
         Bottom : constant Long_Float :=
           Long_Float'Value (Text (Slash + 1 .. Text'Last));
         Root   : constant Long_Float :=
           Ada.Numerics.Long_Elementary_Functions.Sqrt (Top / Bottom);
      begin
         return (if Text (Text'First) = '-' then -Root else Root);
      end;
   end Exact;

   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when others        => "ok");

   generic
      with package S is new Ricemath_Sht.Wigner_3J (<>);
   procedure Replay_For;

   procedure Replay_For is
      Tol    : constant Long_Float :=
        Long_Float'Max (1.0e-14, 4.0 * Long_Float (S.Real'Epsilon));
      Result : constant Read_Result := Read (Fixture_Path);
      St     : Error;
      V      : S.Real;
      Seen   : Natural := 0;
   begin
      Assert (Result.Ok, "wigner.tsv reads");
      for Fields of Result.Data.Rows loop
         declare
            Kind : constant String := Fields (1);
            A    : constant Six := Ints (Fields (2));
            Want : Long_Float;
         begin
            if Kind = "w3j_exact" or else Kind = "w3j_big" then
               Want :=
                 (if Kind = "w3j_exact"
                  then Exact (Fields (4))
                  else Parse (Fields (4)).Value);
               S.Wigner_3J (A (1), A (2), A (3), A (4), A (5), A (6), V, St);
               Assert (St.Kind = Ok, Kind & " status");
               Assert (abs (Long_Float (V) - Want) <= Tol, Kind & " value");
               Seen := Seen + 1;
            elsif Kind = "cg" then
               S.Clebsch_Gordan
                 (A (1), A (2), A (3), A (4), A (5), A (6), V, St);
               Assert (St.Kind = Ok, "cg status");
               Assert
                 (abs (Long_Float (V) - Parse (Fields (4)).Value) <= Tol,
                  "cg value");
               Seen := Seen + 1;
            elsif Kind = "gaunt" then
               S.Gaunt (A (1), A (2), A (3), A (4), A (5), A (6), V, St);
               Assert (St.Kind = Ok, "gaunt status");
               Assert
                 (abs (Long_Float (V) - Parse (Fields (4)).Value) <= Tol,
                  "gaunt value");
               Seen := Seen + 1;
            end if;
         end;
      end loop;
      Assert (Seen = 383, "383 symbol rows");
   end Replay_For;

   procedure Replay_Double is new Replay_For (Wd);
   procedure Replay_Single is new Replay_For (Ws);

   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Double;
      Replay_Single;
   end Check_Replay;

   procedure Check_All_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Result : constant Read_Result := Read (Fixture_Path);
      Seen   : Natural := 0;
   begin
      Assert (Result.Ok, "wigner.tsv reads");
      for Fields of Result.Data.Rows loop
         if Fields (1) = "w3j_all" then
            declare
               Parts : constant Row := Split (Fields (2), ';');
               J1    : constant Natural := Natural'Value (Parts (1));
               J2    : constant Natural := Natural'Value (Parts (2));
               M1    : constant Integer := Integer'Value (Parts (3));
               M2    : constant Integer := Integer'Value (Parts (4));
               Want  : Row;
               Good  : Boolean;
               Min   : Natural;
               Count : Natural;
               St    : Error;
            begin
               Want := Replay.Items (Fields (4), Good);
               Assert (Good, "list parses");
               Wd.Wigner_3J_Range (J1, J2, M1, M2, Min, Count, St);
               Assert
                 (St.Kind = Ok and then Count = Natural (Want.Length),
                  "count");
               declare
                  Out_Items : Wd.Real_Array (0 .. Count - 1) :=
                    [others => 0.0];
                  First     : Natural;
               begin
                  Wd.Wigner_3J_All (J1, J2, M1, M2, Out_Items, First, St);
                  Assert (St.Kind = Ok and then First = Min, "first");
                  for I in Out_Items'Range loop
                     Assert
                       (abs (Out_Items (I)
                             - Parse (Want.Element (I + 1)).Value)
                        <= 1.0e-14,
                        "w3j_all item");
                  end loop;
               end;
               Seen := Seen + 1;
            end;
         end if;
      end loop;
      Assert (Seen = 9, "9 w3j_all rows");
   end Check_All_Rows;

   procedure Check_Forbidden (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V     : Long_Float;
      St    : Error;
      Min   : Natural;
      Count : Natural;
   begin
      Wd.Wigner_3J (3, 3, 3, 1, 1, 1, V, St);
      Assert (St.Kind = Ok and then V = 0.0, "orders do not sum to 0");
      Wd.Gaunt (1, 1, 1, 0, 0, 0, V, St);
      Assert (St.Kind = Ok and then V = 0.0, "odd gaunt");
      Wd.Wigner_3J_Range (1, 1, 1, 1, Min, Count, St);
      Assert (Min = 2 and then Count = 1, "range");
   end Check_Forbidden;

   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V     : Long_Float;
      St    : Error;
      Min   : Natural;
      Count : Natural;
      Two   : Wd.Real_Array (0 .. 1) := [others => 0.0];
   begin
      Wd.Wigner_3J (1024, 1, 1, 0, 0, 0, V, St);
      Assert (Name_Of (St) = "j1", "j1");
      Wd.Wigner_3J (1, 1, 2047, 0, 0, 0, V, St);
      Assert (Name_Of (St) = "j3", "j3");
      Wd.Wigner_3J (1, 1, 1, 0, 0, 2, V, St);
      Assert (Name_Of (St) = "m3", "m3");
      Wd.Wigner_3J_Range (1, 1, 2, 0, Min, Count, St);
      Assert (Name_Of (St) = "m1", "m1");
      Wd.Wigner_3J_All (1, 1, 0, 0, Two, Min, St);
      Assert (St.Kind = Length and then Name_Of (St) = "out", "out");
      Wd.Clebsch_Gordan (1, 0, 1, 0, 2047, 0, V, St);
      Assert (Name_Of (St) = "j", "j");
      Wd.Gaunt (1, 1024, 1, 0, 0, 0, V, St);
      Assert (Name_Of (St) = "l2", "l2");
   end Check_Invalid;

   --  The values printed in the examples of docs/ada.md.
   procedure Check_Page_Values (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      V     : Long_Float;
      St    : Error;
      Min   : Natural;
      Count : Natural;
      Items : Wd.Real_Array (0 .. 2);
   begin
      Wd.Wigner_3J (1, 1, 0, 0, 0, 0, V, St);
      Assert (abs (V + 0.5773502692) < 5.0e-11, "page wigner_3j");
      Wd.Wigner_3J_Range (1, 1, 0, 0, Min, Count, St);
      Assert (Min = 0 and then Count = 3, "page range");
      Wd.Wigner_3J_All (1, 1, 0, 0, Items, Min, St);
      Assert (abs (Items (2) - 0.3651483717) < 5.0e-11, "page all");
      Wd.Clebsch_Gordan (1, 0, 1, 0, 2, 0, V, St);
      Assert (abs (V - 0.8164965809) < 5.0e-11, "page cg");
      Wd.Gaunt (1, 1, 2, 0, 0, 0, V, St);
      Assert (abs (V - 0.2523132522) < 5.0e-11, "page gaunt");
      Wd.Wigner_3J_All (1, 1, 0, 0, Items (0 .. 1), Min, St);
      Assert (Message (St) = "out: length 2, expected 3", "page error");
   end Check_Page_Values;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht wigner 3j");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Replay'Access, "Fixture replay, both types");
      Register_Routine (T, Check_All_Rows'Access, "Whole family rows");
      Register_Routine (T, Check_Forbidden'Access, "Forbidden gives zero");
      Register_Routine
        (T, Check_Page_Values'Access, "Values of the page examples");
      Register_Routine (T, Check_Invalid'Access, "Errors name the argument");
   end Register_Tests;

end Wigner_Tests;
