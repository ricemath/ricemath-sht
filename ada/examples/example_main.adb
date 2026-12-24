with Ada.Text_IO;
with Ricemath_Example;

--  Prints the output of the example of docs/ada.md.
procedure Example_Main is
begin
   Ada.Text_IO.Put (Ricemath_Example.Run);
end Example_Main;
