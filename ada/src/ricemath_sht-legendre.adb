with Ricemath_Sht.Float_Ops;

package body Ricemath_Sht.Legendre
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package D is new Ricemath_Sht.Float_Ops (Long_Float);
   package R is new Ricemath_Sht.Float_Ops (Real);

   --  2^256, 2^-256, 2^-128 and 2^128: exact powers of 2.
   Big   : constant Long_Float := Long_Float'Scaling (1.0, 256);
   Small : constant Long_Float := Long_Float'Scaling (1.0, -256);
   Tiny  : constant Long_Float := Long_Float'Scaling (1.0, -128);
   Limit : constant Long_Float := Long_Float'Scaling (1.0, 128);

   --  1 / sqrt (4 pi).
   Inv_Sqrt_4pi : constant Long_Float := 0.282_094_791_773_878_14;

   --  The value v * 2^(256 e) for e <= 0, or 0 when it is below the range.
   function Unscale (V, E : Long_Float) return Long_Float is
      Result : Long_Float := V;
      K      : Long_Float := E;
   begin
      if E = 0.0 then
         return V;
      elsif E < -8.0 then
         return 0.0;
      end if;
      while K < 0.0 loop
         Result := Result * Small;
         K := K + 1.0;
      end loop;
      return Result;
   end Unscale;

   --  The factor sqrt ((2 k + 1) / (2 k)) of the start value, for the
   --  step k - 1 with k = Index + 1.
   function Start_Factor (Index : Natural) return Long_Float is
      K : constant Long_Float := Long_Float (Index) + 1.0;
   begin
      return D.Sqrt ((2.0 * K + 1.0) / (2.0 * K));
   end Start_Factor;

   --  The two recurrence coefficients of the step I for the order Mf.
   procedure Coefficients
     (Mf : Long_Float; I : Natural; A, B : out Long_Float)
   is
      N  : constant Long_Float := Mf + Long_Float (I) + 1.0;
      L  : constant Long_Float := N - 1.0;
      Dn : constant Long_Float := 4.0 * L * L - 1.0;
   begin
      A := D.Sqrt ((4.0 * N * N - 1.0) / (N * N - Mf * Mf));
      B := D.Sqrt ((L * L - Mf * Mf) / (if Dn > 1.0 then Dn else 1.0));
   end Coefficients;

   --  One step of the start value, from order k to k + 1. False when the
   --  value is 0; later steps then change nothing.
   procedure Advance
     (V, E : in out Long_Float; Factor, X : Long_Float; Go_On : out Boolean)
   is
      Arg : constant Long_Float := 1.0 - X * X;
      S   : constant Long_Float := D.Sqrt (if Arg > 0.0 then Arg else 0.0);
   begin
      V := V * (-Factor * S);
      Go_On := V /= 0.0;
      if Go_On and then abs V < Tiny then
         V := V * Big;
         E := E - 1.0;
      end if;
   end Advance;

   --  The recurrence for the degrees M .. M + Count - 1. Each value goes to
   --  Item (Item'First + I) when Store is true; Last is the final value.
   procedure Walk
     (M, Count : Natural;
      X        : Long_Float;
      Store    : Boolean;
      Item     : in out Real_Array;
      Last     : out Long_Float)
   is
      V          : Long_Float := Inv_Sqrt_4pi;
      E          : Long_Float := 0.0;
      Mf         : constant Long_Float := Long_Float (M);
      Prev       : Long_Float := 0.0;
      Cur        : Long_Float;
      Next, A, B : Long_Float;
      Go_On      : Boolean;
   begin
      for K in 0 .. M - 1 loop
         Advance (V, E, Start_Factor (K), X, Go_On);
         exit when not Go_On;
      end loop;
      Cur := V;
      Last := 0.0;
      for I in 0 .. Count - 1 loop
         Last := Unscale (Cur, E);
         if Store then
            Item (Item'First + I) := Real (Last);
         end if;
         if I + 1 < Count then
            Coefficients (Mf, I, A, B);
            Next := A * (X * Cur - B * Prev);
            Prev := Cur;
            Cur := Next;
            if E < 0.0 and then abs Cur > Limit then
               Cur := Cur * Small;
               Prev := Prev * Small;
               E := E + 1.0;
            end if;
         end if;
      end loop;
   end Walk;

   function Cosine_Bad (X : Real) return Boolean
   is (not R.Is_Finite (X) or else abs X > 1.0);

   --  The common checks of the Rust check function.
   function Check (M, Count : Natural; X : Real) return Error is
   begin
      if Cosine_Bad (X) then
         return
           Invalid_Input_Error ("cosine", "must be finite and in [-1, 1]");
      elsif M > Max_Degree then
         return
           Invalid_Input_Error
             ("m", "is larger than the largest degree 16384");
      elsif Count > Max_Degree + 1 - Natural'Min (M, Max_Degree) then
         return Invalid_Input_Error ("out", "reaches a degree above 16384");
      end if;
      return (Kind => Ok);
   end Check;

   procedure Column
     (M      : Natural;
      Cosine : Real;
      Item   : in out Real_Array;
      Status : out Error)
   is
      Last : Long_Float;
   begin
      if Item'Length = 0 then
         Status := Length_Error ("out", 1, 0);
         return;
      end if;
      Status := Check (M, Item'Length, Cosine);
      if Status.Kind /= Ok then
         return;
      end if;
      Walk (M, Item'Length, Long_Float (Cosine), True, Item, Last);
   end Column;

   procedure Value
     (M      : Natural;
      Degree : Natural;
      X      : Real;
      Result : out Real;
      Status : out Error)
   is
      Empty : Real_Array (1 .. 0);
      Last  : Long_Float;
   begin
      Result := 0.0;
      if Degree < M then
         Status := Invalid_Input_Error ("degree", "must not be below m");
      elsif Degree > Max_Degree then
         Status :=
           Invalid_Input_Error
             ("degree", "is larger than the largest degree 16384");
      elsif Cosine_Bad (X) then
         Status := Invalid_Input_Error ("x", "must be finite and in [-1, 1]");
      else
         Status := Check (M, Degree - M + 1, X);
         if Status.Kind = Ok then
            Walk (M, Degree - M + 1, Long_Float (X), False, Empty, Last);
            Result := Real (Last);
         end if;
      end if;
   end Value;

end Ricemath_Sht.Legendre;
