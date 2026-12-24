package body Ricemath_Sht
  with SPARK_Mode => On
is

   function To_Text (Item : String) return Text is
      Last   : constant Natural := Natural'Min (Item'Length, Max_Text);
      Stop   : constant Integer :=
        (if Item'Length <= Max_Text
         then Item'Last
         else Item'First + (Max_Text - 1));
      Result : Text;
   begin
      Result.Size := Last;
      Result.Data (1 .. Last) := Item (Item'First .. Stop);
      return Result;
   end To_Text;

   function Image (Item : Text) return String is
   begin
      return Item.Data (1 .. Item.Size);
   end Image;

   function Number_Image (Item : Natural) return String
   with SPARK_Mode => Off  --  Natural'Image is not in SPARK.
   is
      Raw : constant String := Natural'Image (Item);
   begin
      return Raw (Raw'First + 1 .. Raw'Last);
   end Number_Image;

   function Invalid_Input_Error (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => To_Text (Name),
         Reason => To_Text (Reason));
   end Invalid_Input_Error;

   function Length_Error
     (Name : String; Expected, Found : Natural) return Error is
   begin
      return
        (Kind        => Length,
         Length_Name => To_Text (Name),
         Expected    => Expected,
         Found       => Found);
   end Length_Error;

   function Overflow_Error (Function_Name : String) return Error is
   begin
      return (Kind => Overflow, Function_Name => To_Text (Function_Name));
   end Overflow_Error;

   function Message (Item : Error) return String
   with SPARK_Mode => Off  --  String concatenation of unbounded length.
   is
   begin
      case Item.Kind is
         when Ok            =>
            return "";

         when Invalid_Input =>
            return Image (Item.Name) & ": " & Image (Item.Reason);

         when Length        =>
            return
              Image (Item.Length_Name)
              & ": length "
              & Number_Image (Item.Found)
              & ", expected "
              & Number_Image (Item.Expected);

         when Overflow      =>
            return Image (Item.Function_Name) & ": the value does not fit";

         when Write         =>
            return "the writer reported an error";
      end case;
   end Message;

end Ricemath_Sht;
