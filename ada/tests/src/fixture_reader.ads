with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

--  Reads a tab-separated fixture file of tests/fixtures/.
--  A line that starts with '#' is a comment. The first other line holds the
--  column names. An error is a value that names the line.

package Fixture_Reader is

   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   subtype Row is Field_Vectors.Vector;

   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");

   type Table is record
      Columns : Row;
      Rows    : Row_Vectors.Vector;
   end record;

   type Read_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Table;

         when False =>
            Message : String (1 .. 120) := [others => ' '];
            Length  : Natural := 0;
      end case;
   end record;

   --  The text of the error, with the path and the line number.
   function Error_Text (Item : Read_Result) return String;

   --  Splits a line at the tab characters.
   function Split (Line : String; Separator : Character) return Row;

   function Read (Path : String) return Read_Result;

   --  The index of a column, or 0 when it is absent.
   function Column (Item : Table; Name : String) return Natural;

   --  A parsed field: Present is False for '-'.
   type Number is record
      Present : Boolean := False;
      Valid   : Boolean := False;
      Value   : Long_Float := 0.0;
   end record;

   --  The words nan, inf and -inf parse; '-' is not present.
   function Parse (Field : String) return Number;

end Fixture_Reader;
