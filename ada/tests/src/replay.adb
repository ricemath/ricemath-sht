package body Replay is

   use Fixture_Reader;

   function Rows (Function_Name : String) return Rows_Result is
      Read_Out : constant Read_Result := Read (Values_Path);
      Result   : Rows_Result (Ok => True);
   begin
      if not Read_Out.Ok then
         return (Ok => False, Items => <>);
      end if;
      for Fields of Read_Out.Data.Rows loop
         if Fields (1) = Function_Name then
            declare
               Args  : constant Row := Split (Fields (2), ';');
               Error : constant String := Fields (3);
               Value : constant String := Fields (4);
               Scale : constant String := Fields (5);
               Item  : Fixture_Row;
            begin
               if Args.Is_Empty
                 or else (Error /= "" and then Value /= "")
                 or else (for some C of Scale => C = ';')
               then
                  return (Ok => False, Items => <>);
               end if;
               Item.Args := Args;
               Item.Error.Append (Error);
               Item.Value.Append (Value);
               Item.Scale.Append (Scale);
               Result.Items.Append (Item);
            end;
         end if;
      end loop;
      if Result.Items.Is_Empty then
         return (Ok => False, Items => <>);
      end if;
      return Result;
   end Rows;

   function Items
     (Text : String; Valid : out Boolean)
      return Fixture_Reader.Field_Vectors.Vector
   is
      Result : Fixture_Reader.Field_Vectors.Vector;
   begin
      Valid := True;
      for Part of Split (Text, ',') loop
         if Part /= "" then
            if Parse (Part).Valid then
               Result.Append (Part);
            else
               Valid := False;
            end if;
         end if;
      end loop;
      return Result;
   end Items;

   function Scale_Of (Item : Fixture_Row) return Long_Float is
      Text : constant String := Item.Scale (1);
   begin
      if Text = "" then
         return 0.0;
      end if;
      return Parse (Text).Value;
   end Scale_Of;

   function Within
     (Got, Want, Tolerance, Scale : Long_Float) return Boolean is
   begin
      if Got /= Got or else Want /= Want then
         return Got /= Got and then Want /= Want;
      elsif abs Want > Long_Float'Last or else abs Got > Long_Float'Last then
         return Got = Want;
      end if;
      return abs (Got - Want) <= Tolerance * Scale;
   end Within;

end Replay;
