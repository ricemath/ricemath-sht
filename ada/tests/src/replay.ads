with Ada.Containers.Vectors;
with Fixture_Reader;

--  The replay helper: the Ada port of tests/common/mod.rs and
--  go/replay_test.go. No tolerance is widened here.
package Replay is

   type Fixture_Row is record
      Args  : Fixture_Reader.Row;
      Error : Fixture_Reader.Row;
      Value : Fixture_Reader.Row;
      Scale : Fixture_Reader.Row;
   end record;

   package Row_Lists is new
     Ada.Containers.Vectors (Positive, Fixture_Row);

   --  The rows of one function. Ok is False when there is none or when a
   --  row is not whole.
   type Rows_Result (Ok : Boolean := False) is record
      Items : Row_Lists.Vector;
   end record;

   Values_Path : constant String := "tests/fixtures/values.tsv";

   function Rows (Function_Name : String) return Rows_Result;

   --  The items of a list with commas; an empty item is skipped.
   --  Valid is False when an item does not parse.
   function Items
     (Text : String; Valid : out Boolean)
      return Fixture_Reader.Field_Vectors.Vector;

   --  The scale of a row: 0 when the field is empty.
   function Scale_Of (Item : Fixture_Row) return Long_Float;

   --  The comparison of a value with its expected value: true when the
   --  absolute error is at most Tolerance * Scale, or both are NaN, or both
   --  are the same infinity.
   function Within
     (Got, Want, Tolerance, Scale : Long_Float) return Boolean;

end Replay;
