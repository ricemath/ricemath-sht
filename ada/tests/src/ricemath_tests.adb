with Ada.Command_Line;
with AUnit.Assertions;
with Ricemath_Sht;
with Ada.Containers;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Fixture_Reader;
with Replay;
with Ricemath_Sht.Float_Ops;
with Ricemath_Sht.Instances;

package body Ricemath_Tests is

   use AUnit.Assertions;
   use Ricemath_Sht;

   procedure Check_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  The gate passes the version of Cargo.toml as the first argument.
      Assert
        (Ada.Command_Line.Argument_Count = 1,
         "the gate gives the Cargo.toml version as an argument");
      Assert
        (Version = Ada.Command_Line.Argument (1),
         "Version equals the version of Cargo.toml");
   end Check_Version;

   procedure Check_Messages (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid_Input_Error ("nside", "must be positive"))
         = "nside: must be positive",
         "invalid input");
      Assert
        (Message (Length_Error ("alm", 10, 7)) = "alm: length 7, expected 10",
         "length");
      Assert
        (Message (Length_Error ("map", 0, 0)) = "map: length 0, expected 0",
         "length zero");
      Assert
        (Message (Overflow_Error ("spin_scratch_len"))
         = "spin_scratch_len: the value does not fit",
         "overflow");
      Assert (Message (Write_Error) = "the writer reported an error", "write");
   end Check_Messages;

   procedure Check_Text_Cut (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Long : constant String (1 .. 100) := [others => 'a'];
   begin
      Assert (Image (To_Text (Long))'Length = Max_Text, "cut to Max_Text");
      Assert (Image (To_Text ("")) = "", "empty text");
   end Check_Text_Cut;

   procedure Check_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Sht.Instances;
   begin
      Assert (Integer'Image (Max_Degree) = " 16384", "MAX_DEGREE");
      Assert
        (Single.Complex_Zero.Re = 0.0 and Single.Complex_Zero.Im = 0.0,
         "Float complex zero");
      Assert
        (Double.Complex_Zero.Re = 0.0 and Double.Complex_Zero.Im = 0.0,
         "Long_Float complex zero");
      Assert
        (Single.Variance_Zero.Covariance = 0.0
         and Single.Variance_Zero.Re = 0.0
         and Single.Variance_Zero.Im = 0.0,
         "Float variance zero");
      Assert
        (Double.Variance_Zero.Covariance = 0.0
         and Double.Variance_Zero.Re = 0.0
         and Double.Variance_Zero.Im = 0.0,
         "Long_Float variance zero");
   end Check_Constants;

   procedure Check_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use type Ada.Containers.Count_Type;
      Result   : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read (Replay.Values_Path);
      type Count is record
         Name : String (1 .. 21);
         Last : Natural;
         Rows : Natural;
      end record;
      Expected : constant array (1 .. 11) of Count :=
        [("equal_area_rings     ", 19, 3),
         ("gauss_legendre_rings ", 20, 8),
         ("legendre_column      ", 18, 20),
         ("legendre_value       ", 28, 22),
         ("polar                ", 5, 12),
         ("power_spectrum       ", 14, 4),
         ("ring_weights         ", 12, 12),
         ("rotate               ", 6, 2),
         ("spin_value           ", 10, 180),
         ("synthesis_at         ", 12, 36),
         ("wigner_d             ", 8, 12)];
   begin
      Assert
        (Result.Ok, "values.tsv reads: " & Fixture_Reader.Error_Text (Result));
      Assert (Result.Data.Rows.Length = 311, "311 data rows, as in Go");
      Assert (Result.Data.Columns.Length = 5, "5 columns");
      Assert (Fixture_Reader.Column (Result.Data, "scale") = 5, "scale");
      for E of Expected loop
         declare
            Name  : constant String :=
              Ada.Strings.Fixed.Trim (E.Name, Ada.Strings.Right);
            Found : constant Replay.Rows_Result := Replay.Rows (Name);
         begin
            Assert (Found.Ok, "rows of " & Name);
            Assert
              (Natural (Found.Items.Length) = E.Rows, "row count of " & Name);
         end;
      end loop;
      Assert (not Replay.Rows ("no_such_function").Ok, "no rows fails");
   end Check_Row_Counts;

   procedure Check_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "/tmp/ricemath_sht_bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "x" & ASCII.HT & "y");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "1");
      Ada.Text_IO.Close (File);
      declare
         Result : constant Fixture_Reader.Read_Result :=
           Fixture_Reader.Read (Path);
         Text   : constant String := Fixture_Reader.Error_Text (Result);
      begin
         Assert (not Result.Ok, "a short row is refused");
         Assert
           (Ada.Strings.Fixed.Index (Text, ":4: 1 fields, expected 2") > 0,
            "the error names the line: " & Text);
      end;
      Assert
        (not Fixture_Reader.Read ("/tmp/ricemath_sht_absent.tsv").Ok,
         "a missing file is an error");
   end Check_Bad_Row;

   procedure Check_Parse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Valid : Boolean;
   begin
      Assert (not Parse ("-").Present, "dash");
      Assert (Parse ("nan").Value /= Parse ("nan").Value, "nan");
      Assert (Parse ("inf").Value > Long_Float'Last, "inf");
      Assert (Parse ("-inf").Value < -Long_Float'Last, "-inf");
      Assert (Parse ("1.5").Value = 1.5, "1.5");
      Assert (not Parse ("x").Valid, "bad number");
      Assert (Natural (Replay.Items ("1.0,,2.0", Valid).Length) = 2, "list");
      Assert (Valid, "list valid");
      Assert (Replay.Within (1.0, 1.0 + 1.0e-12, 1.0e-9, 1.0), "within");
      Assert (not Replay.Within (1.0, 1.1, 1.0e-9, 1.0), "not within");
   end Check_Parse;

   generic
      type Real is digits <>;
      Tolerance : Long_Float;
   procedure Check_Helpers_For;

   procedure Check_Helpers_For is
      package Ops is new Ricemath_Sht.Float_Ops (Real);
      use Ops;
      S, C : Real;
      function Near (A : Real; B : Long_Float) return Boolean
      is (Replay.Within (To_F64 (A), B, Tolerance, 1.0));
   begin
      Assert (Round (2.5) = 3.0 and Round (-2.5) = -3.0, "round");
      Assert (Sqrt (4.0) = 2.0, "sqrt");
      Assert (Near (Ln (Exp (1.0)), 1.0), "ln exp");
      Sin_Cos (0.0, S, C);
      Assert (S = 0.0 and C = 1.0 and Cos (0.0) = 1.0, "sin_cos");
      Assert (Atan2 (1.0, 0.0) > 1.57, "atan2");
      Assert (Near (Atan2 (1.0, 1.0), 0.7853981633974483), "atan2 pi/4");
      Assert (Hypot (3.0, 4.0) = 5.0, "hypot");
      Assert
        (not Is_Finite (Infinity) and not Is_Finite (Not_A_Number), "finite");
      Assert (Is_Nan (Sqrt (-1.0)), "sqrt negative");
      Assert (Exp (1000.0) = Infinity, "exp overflow");
      Assert (Ln (0.0) = -Infinity, "ln zero");
      Assert (Near (Epsilon, Long_Float (Real'Epsilon)), "epsilon");
      Assert (Near (From_F64 (0.5), 0.5), "from_f64");
   end Check_Helpers_For;

   procedure Check_Single is new Check_Helpers_For (Float, 1.0e-6);
   procedure Check_Double is new Check_Helpers_For (Long_Float, 1.0e-14);

   procedure Check_Float_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Check_Single;
      Check_Double;
   end Check_Float_Helpers;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_sht crate");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Check_Messages'Access, "Error texts equal Rust");
      Register_Routine (T, Check_Text_Cut'Access, "Text is cut");
      Register_Routine (T, Check_Constants'Access, "Constants, both types");
      Register_Routine (T, Check_Row_Counts'Access, "Row counts equal Go");
      Register_Routine (T, Check_Bad_Row'Access, "Bad row names the line");
      Register_Routine (T, Check_Parse'Access, "Fields and tolerance");
      Register_Routine (T, Check_Float_Helpers'Access, "Float helpers");
   end Register_Tests;

end Ricemath_Tests;
