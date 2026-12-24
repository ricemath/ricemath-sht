with Ricemath_Sht.Float_Ops;

package body Ricemath_Sht.Quadrature
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package D is new Ricemath_Sht.Float_Ops (Long_Float);

   Pi : constant Long_Float := 3.141592653589793;

   function Square (V : Long_Float) return Long_Float
   is (V * V);

   --  The Legendre polynomial of degree N at X and its derivative, for
   --  abs X < 1.
   procedure Legendre (N : Natural; X : Long_Float; P, Slope : out Long_Float)
   is
      Before : Long_Float := 1.0;
      Cur    : Long_Float := X;
      Next   : Long_Float;
      Lf     : Long_Float;
   begin
      for L in 2 .. N loop
         Lf := Long_Float (L);
         --  The difference form keeps the error small near x = 1.
         Next := X * Cur + (Lf - 1.0) / Lf * (X * Cur - Before);
         Before := Cur;
         Cur := Next;
      end loop;
      P := Cur;
      Slope := Long_Float (N) * (Before - X * Cur) / ((1.0 - X) * (1.0 + X));
   end Legendre;

   --  One positive node and its weight.
   procedure Node (N, Ring : Natural; X, Weight : out Long_Float) is
      Angle          : constant Long_Float :=
        (Long_Float (Ring) + 0.75) / (Long_Float (N) + 0.5);
      P, Slope, Step : Long_Float;
   begin
      X := D.Cos (Pi * Angle);
      for Iteration in 1 .. 8 loop
         Legendre (N, X, P, Slope);
         Step := P / Slope;
         X := X - Step;
         exit when abs Step < 1.0e-15;
      end loop;
      Legendre (N, X, P, Slope);
      Weight := 2.0 / ((1.0 - X) * (1.0 + X) * Square (Slope));
   end Node;

   procedure Gauss_Legendre_Rings
     (Cosines : in out Real_Array;
      Weights : in out Real_Array;
      Status  : out Error)
   is
      Found : constant Natural := Cosines'Length;
      N     : constant Natural := Found;
      Half  : constant Natural := N / 2;
   begin
      if Found = 0 or else Found > 65535 then
         Status := Length_Error ("cosines", 1, Found);
         return;
      end if;
      if Weights'Length /= Found then
         Status := Length_Error ("weights", Found, Weights'Length);
         return;
      end if;
      for I in 0 .. N - 1 loop
         declare
            Ring   : constant Natural := (if I < Half then I else N - 1 - I);
            Sign   : constant Long_Float := (if I < Half then 1.0 else -1.0);
            X, W   : Long_Float;
            P, Slp : Long_Float;
         begin
            if 2 * I + 1 = N then
               --  The middle ring of an odd grid is the equator.
               Legendre (N, 0.0, P, Slp);
               X := 0.0;
               W := 2.0 / Square (Slp);
            else
               Node (N, Ring, X, W);
               X := Sign * X;
            end if;
            Cosines (Cosines'First + I) := Real (X);
            Weights (Weights'First + I) := Real (W);
         end;
      end loop;
      Status := (Kind => Ok);
   end Gauss_Legendre_Rings;

end Ricemath_Sht.Quadrature;
