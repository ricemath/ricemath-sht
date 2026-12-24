with Ada.Characters.Latin_1;
with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Example;

package body Docs_Tests is

   use AUnit.Assertions;

   Doc_Path     : constant String := "docs/ada.md";
   Example_Path : constant String := "ada/examples/ricemath_example.adb";
   Alire_Path   : constant String := "ada/alire.toml";
   Marker       : constant String :=
     "<!-- expected output of ada/examples/ricemath_example.adb -->";

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   use type Ada.Containers.Count_Type;

   function Read_Lines (Path : String) return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Starts (Text, Prefix : String) return Boolean
   is (Text'Length >= Prefix'Length
       and then Text (Text'First .. Text'First + Prefix'Length - 1) = Prefix);

   function Has (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   --  The lines of the fenced block that follows line From (the first fence
   --  line at or after From starts the block). First gets the line number
   --  of the first block line.
   function Block
     (Lines : Line_Vectors.Vector; From : Positive; First : out Positive)
      return Line_Vectors.Vector
   is
      Result : Line_Vectors.Vector;
      Index  : Positive := From;
   begin
      while not Starts (Lines (Index), "```") loop
         Index := Index + 1;
      end loop;
      Index := Index + 1;
      First := Index;
      while not Starts (Lines (Index), "```") loop
         Result.Append (Lines (Index));
         Index := Index + 1;
      end loop;
      return Result;
   end Block;

   function Find (Lines : Line_Vectors.Vector; Prefix : String) return Positive
   is
   begin
      for I in Lines.First_Index .. Lines.Last_Index loop
         if Starts (Lines (I), Prefix) then
            return I;
         end if;
      end loop;
      Assert (False, "docs/ada.md has no line that starts with " & Prefix);
      return 1;
   end Find;

   --  Compares the block of the document with the wanted lines and names
   --  the first line that differs.
   procedure Compare
     (Got, Want : Line_Vectors.Vector; First : Positive; What : String) is
   begin
      for I in 1 .. Natural'Min (Natural (Got.Length), Natural (Want.Length))
      loop
         Assert
           (Got (I) = Want (I),
            What
            & ": docs/ada.md line"
            & Integer'Image (First + I - 1)
            & " differs. Document: "
            & Got (I)
            & " Program: "
            & Want (I));
      end loop;
      Assert
        (Got.Length = Want.Length,
         What
         & ": docs/ada.md has"
         & Integer'Image (Natural (Got.Length))
         & " lines, the program has"
         & Integer'Image (Natural (Want.Length)));
   end Compare;

   function Split (Text : String) return Line_Vectors.Vector is
      Result : Line_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   procedure Check_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc   : constant Line_Vectors.Vector := Read_Lines (Doc_Path);
      Quick : constant Positive := Find (Doc, "## Quick start");
      First : Positive;
   begin
      Compare
        (Block (Doc, Quick, First),
         Read_Lines (Example_Path),
         First,
         "the code");
      Compare
        (Block (Doc, Find (Doc, Marker), First),
         Split (Ricemath_Example.Run),
         First,
         "the output");
   end Check_Example;

   function Capital (Item : String) return String is
      Result : String := Item;
   begin
      for I in Result'Range loop
         if I = Result'First or else Result (I - 1) = '_' then
            Result (I) := Ada.Characters.Handling.To_Upper (Result (I));
         end if;
      end loop;
      return Result;
   end Capital;

   function Label (Item : Positive) return String
   is (case Item is
         when 1      => "**In plain words:**",
         when 2      => "**Call:**",
         when 3      => "**Inputs:**",
         when 4      => "**Result:**",
         when 5      => "**Errors:**",
         when 6      => "**Example:**",
         when others => "**Method:**");

   --  The section of the heading line Head must have each label.
   procedure Check_Section
     (Doc : Line_Vectors.Vector; Head : Positive; Name : String)
   is
      Index : Positive := Head + 1;
      Seen  : array (1 .. 7) of Boolean := [others => False];
   begin
      while Index <= Doc.Last_Index and then not Starts (Doc (Index), "##")
      loop
         for L in 1 .. 7 loop
            if Starts (Doc (Index), Label (L)) then
               Seen (L) := True;
            end if;
         end loop;
         Index := Index + 1;
      end loop;
      for L in 1 .. 7 loop
         Assert (Seen (L), "The section " & Name & " has no " & Label (L));
      end loop;
   end Check_Section;

   procedure Check_Spec (Doc : Line_Vectors.Vector; Path, Pkg : String) is
      Lines : constant Line_Vectors.Vector := Read_Lines (Path);
   begin
      for Line of Lines loop
         for Kind in 1 .. 2 loop
            declare
               Word : constant String :=
                 (if Kind = 1 then "   procedure " else "   function ");
            begin
               if Starts (Line, Word) then
                  declare
                     Rest : constant String :=
                       Line (Line'First + Word'Length .. Line'Last);
                     Stop : Natural := Rest'Last;
                     Name : constant String := Pkg & ".";
                  begin
                     for I in Rest'Range loop
                        if Rest (I) in ' ' | ';' | '(' then
                           Stop := I - 1;
                           exit;
                        end if;
                     end loop;
                     declare
                        Full : constant String :=
                          Name & Rest (Rest'First .. Stop);
                        Head : constant String := "### `" & Full & "`";
                        Pos  : Natural := 0;
                     begin
                        for I in Doc.First_Index .. Doc.Last_Index loop
                           if Doc (I) = Head then
                              Pos := I;
                           end if;
                        end loop;
                        Assert (Pos > 0, "docs/ada.md has no section " & Head);
                        Check_Section (Doc, Pos, Full);
                     end;
                  end;
               end if;
            end;
         end loop;
      end loop;
   end Check_Spec;

   procedure Check_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc    : constant Line_Vectors.Vector := Read_Lines (Doc_Path);
      Prefix : constant String := "ricemath_sht-";
      Names  : constant array (1 .. 6) of String (1 .. 11) :=
        ["legendre   ",
         "quadrature ",
         "rings_api  ",
         "uncertainty",
         "rotation   ",
         "spin       "];
   begin
      Check_Spec (Doc, "ada/src/ricemath_sht.ads", "Ricemath_Sht");
      for Padded of Names loop
         declare
            Name : constant String :=
              Ada.Strings.Fixed.Trim (Padded, Ada.Strings.Both);
         begin
            Check_Spec
              (Doc, "ada/src/" & Prefix & Name & ".ads", Capital (Name));
         end;
      end loop;
   end Check_Functions;

   function Value_Of (Lines : Line_Vectors.Vector; Key : String) return String
   is
   begin
      for Line of Lines loop
         if Starts (Line, Key & " = ") then
            return Line (Line'First + Key'Length + 3 .. Line'Last);
         end if;
      end loop;
      Assert (False, "ada/alire.toml has no field " & Key);
      return "";
   end Value_Of;

   procedure Check_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Lines  : constant Line_Vectors.Vector := Read_Lines (Alire_Path);
      Desc   : constant String := Value_Of (Lines, "description");
      Tags   : constant String := Value_Of (Lines, "tags");
      Count  : Natural := 0;
      Start  : Natural := 0;
      Linked : Boolean := False;
   begin
      --  The text of the description has two quotation marks around it.
      Assert (Desc'Length - 2 <= 72, "the description has at most 72 chars");
      Assert (Desc'Length > 2, "the description is not empty");
      Assert
        (Starts (Value_Of (Lines, "long-description"), """""""\"),
         "long-description is a multi-line text");
      for Line of Lines loop
         Linked := Linked or else Has (Line, "https://ricemath.com/sht");
      end loop;
      Assert (Linked, "the long description has the link");
      Assert
        (Value_Of (Lines, "website") = """https://ricemath.com/sht""",
         "website");
      Assert (Value_Of (Lines, "authors") = "[""Kevin J. Rice""]", "authors");
      Assert
        (Value_Of (Lines, "maintainers")
         = "[""Kevin J. Rice <info@ricemath.com>""]",
         "maintainers");
      Assert
        (Value_Of (Lines, "maintainers-logins") = "[""justanyone""]",
         "maintainers-logins");
      Assert (Value_Of (Lines, "licenses")'Length > 2, "licenses");
      for I in Tags'Range loop
         if Tags (I) = '"' then
            if Start = 0 then
               Start := I;
            else
               Assert (I - Start - 1 <= 15, "a tag has at most 15 chars");
               Count := Count + 1;
               Start := 0;
            end if;
         end if;
      end loop;
      Assert (Count > 0, "there is at least one tag");
   end Check_Alire;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada page, example and Alire text");
   end Name;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Check_Example'Access, "The example equals docs/ada.md");
      Register_Routine
        (T, Check_Functions'Access, "Each public function has a section");
      Register_Routine
        (T, Check_Alire'Access, "The Alire file has every field");
   end Register_Tests;

end Docs_Tests;
