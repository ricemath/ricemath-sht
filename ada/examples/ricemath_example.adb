with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Sht;
with Ricemath_Sht.Legendre;

package body Ricemath_Example is

   package Legendre is new Ricemath_Sht.Legendre (Long_Float);

   function Fixed (Item : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Item, Aft => 10, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fixed;

   function Run return String is
      use type Ricemath_Sht.Error_Kind;
      New_Line : constant Character := Ada.Characters.Latin_1.LF;
      Values   : Legendre.Real_Array (0 .. 4);
      Refused  : Legendre.Real_Array (0 .. 3);
      Status   : Ricemath_Sht.Error;
   begin
      Legendre.Column (0, 0.0, Values, Status);
      if Status.Kind /= Ricemath_Sht.Ok then
         return "error: " & Ricemath_Sht.Message (Status) & New_Line;
      end if;
      declare
         Success : constant String :=
           "degree 0: "
           & Fixed (Values (0))
           & New_Line
           & "degree 2: "
           & Fixed (Values (2))
           & New_Line
           & "degree 4: "
           & Fixed (Values (4))
           & New_Line;
      begin
         Legendre.Column (0, 2.0, Refused, Status);
         return
           Success
           & "error kind: "
           & Ricemath_Sht.Error_Kind'Image (Status.Kind)
           & New_Line
           & "text: "
           & Ricemath_Sht.Message (Status)
           & New_Line;
      end;
   end Run;

end Ricemath_Example;
