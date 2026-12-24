with Ada.Text_IO;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   Zero : constant Long_Float := 0.0;

   --  Volatile: the compiler must not fold the overflow at compile time.
   pragma
     Warnings
       (Off,
        "*is not modified*",
        Reason => "a volatile read keeps the overflow at run time");
   Largest : Long_Float := Long_Float'Last
   with Volatile;

   function Error_Text (Item : Read_Result) return String is
   begin
      return (if Item.Ok then "" else Item.Message (1 .. Item.Length));
   end Error_Text;

   function Failure (Text : String) return Read_Result is
      Cut    : constant Natural := Natural'Min (Text'Length, 120);
      Result : Read_Result (Ok => False);
   begin
      Result.Message (1 .. Cut) := Text (Text'First .. Text'First + Cut - 1);
      Result.Length := Cut;
      return Result;
   end Failure;

   function Split (Line : String; Separator : Character) return Row is
      Result : Row;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Separator then
            Result.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Line (Start .. Line'Last));
      return Result;
   end Split;

   function Image (Item : Natural) return String is
      Raw : constant String := Natural'Image (Item);
   begin
      return Raw (Raw'First + 1 .. Raw'Last);
   end Image;

   function Strip (Line : String) return String is
   begin
      if Line'Length > 0 and then Line (Line'Last) = ASCII.CR then
         return Line (Line'First .. Line'Last - 1);
      end if;
      return Line;
   end Strip;

   function Read (Path : String) return Read_Result is
      File   : Ada.Text_IO.File_Type;
      Data   : Table;
      Number : Natural := 0;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            return Failure (Path & ": cannot open");
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Strip (Ada.Text_IO.Get_Line (File));
            Fields : Row;
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            else
               Fields := Split (Line, ASCII.HT);
               if Data.Columns.Is_Empty then
                  Data.Columns := Fields;
               elsif Fields.Length /= Data.Columns.Length then
                  Ada.Text_IO.Close (File);
                  return
                    Failure
                      (Path
                       & ":"
                       & Image (Number)
                       & ": "
                       & Image (Natural (Fields.Length))
                       & " fields, expected "
                       & Image (Natural (Data.Columns.Length)));
               else
                  Data.Rows.Append (Fields);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return (Ok => True, Data => Data);
   end Read;

   function Column (Item : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (Item.Columns.Length) loop
         if Item.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Parse (Field : String) return Number is
      Huge : constant Long_Float := Largest;
   begin
      if Field = "-" then
         return (Present => False, Valid => True, Value => Zero);
      elsif Field = "inf" then
         return (Present => True, Valid => True, Value => Huge + Huge);
      elsif Field = "-inf" then
         return (Present => True, Valid => True, Value => -(Huge + Huge));
      elsif Field = "nan" then
         return
           (Present => True,
            Valid   => True,
            Value   => (Huge + Huge) - (Huge + Huge));
      end if;
      return
        (Present => True, Valid => True, Value => Long_Float'Value (Field));
   exception
      when Constraint_Error =>
         return (Present => False, Valid => False, Value => Zero);
   end Parse;

end Fixture_Reader;
