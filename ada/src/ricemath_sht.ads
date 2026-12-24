--  Spherical harmonic transforms: the Ada port of the Rust crate.
--  An error is a value, not an exception.

package Ricemath_Sht
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.0.0";

   Max_Degree : constant := 16384;

   --  Text of at most Max_Text characters, with no allocation.
   Max_Text : constant := 64;

   type Text is record
      Size : Natural range 0 .. Max_Text := 0;
      Data : String (1 .. Max_Text) := [others => ' '];
   end record;

   --  Cuts the argument to Max_Text characters.
   function To_Text (Item : String) return Text;

   function Image (Item : Text) return String;

   type Error_Kind is (Ok, Invalid_Input, Length, Overflow, Write);

   --  One variant for each variant of the Rust Error, and Ok for no error.
   type Error (Kind : Error_Kind := Ok) is record
      case Kind is
         when Ok | Write =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when Length =>
            Length_Name : Text;
            Expected    : Natural;
            Found       : Natural;

         when Overflow =>
            Function_Name : Text;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error;

   function Length_Error
     (Name : String; Expected, Found : Natural) return Error;

   function Overflow_Error (Function_Name : String) return Error;

   Write_Error : constant Error := (Kind => Write);

   --  The text of the Rust Display for the error.
   function Message (Item : Error) return String;

   type Ring_Family is
     (Gauss_Legendre, Clenshaw_Curtis, Fejer, Driscoll_Healy);

   type Rings is record
      Family : Ring_Family := Gauss_Legendre;
      Count  : Natural := 0;
   end record;

   type Grid is record
      Ring_Set   : Rings;
      Longitudes : Natural := 0;
   end record;

end Ricemath_Sht;
