with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Sht.Legendre;
with Ricemath_Sht.Quadrature;
with Ricemath_Sht.Wigner_3J;

package body Ricemath_Sht.Masked
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   use Ada.Numerics.Long_Elementary_Functions;

   package Wigner is new Ricemath_Sht.Wigner_3J (Long_Float);
   package Leg is new Ricemath_Sht.Legendre (Long_Float);
   package Quad is new Ricemath_Sht.Quadrature (Long_Float);

   Top_Max : constant := 1023;
   Pi      : constant Long_Float := Ada.Numerics.Pi;

   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Bad (Name, Reason : String) return Error
   is (Invalid_Input_Error (Name, Reason));

   function Check_Length
     (Name : String; Found, Expected : Natural) return Error
   is (if Found = Expected
       then (Kind => Ok)
       else Length_Error (Name, Expected, Found));

   function Num (V : Natural) return Long_Float
   is (Long_Float (V));

   --  The Rust message of a bad bin list.
   function Edges_Status (Edges : Edge_Array; Limit : Natural) return Error is
      Good : Boolean := Edges'Length >= 2;
   begin
      for I in Edges'First + 1 .. Edges'Last loop
         Good := Good and then Edges (I - 1) < Edges (I);
      end loop;
      if not Good then
         return Bad ("edges", "need 2 or more edges that rise strictly");
      elsif Edges (Edges'Last) > Limit then
         return Bad ("edges", "the last edge is too large");
      end if;
      return (Kind => Ok);
   end Edges_Status;

   function W_At (W : Real_Array; Degree : Natural) return Long_Float
   is (if Degree < W'Length then Long_Float (W (W'First + Degree)) else 0.0);

   procedure Coupling_Check
     (W : Real_Array; Top : Natural; Items : Real_Array; Status : out Error) is
   begin
      Status := (Kind => Ok);
      if Top > Top_Max then
         Status := Bad ("top", "must be at most 1023");
         return;
      end if;
      if W'Length = 0 then
         Status := Bad ("w", "must be not empty, finite and not negative");
         return;
      end if;
      for V of W loop
         if not Finite (V) or else V < 0.0 then
            Status := Bad ("w", "must be not empty, finite and not negative");
            return;
         end if;
      end loop;
      Status := Check_Length ("out", Items'Length, (Top + 1) * (Top + 1));
   end Coupling_Check;

   procedure Coupling_Sum
     (W      : Real_Array;
      L1, L2 : Natural;
      Sum    : out Long_Float;
      Status : out Error)
   is
      Family : Wigner.Real_Array (0 .. 2 * L1) := [others => 0.0];
      First  : Natural;
   begin
      Sum := 0.0;
      Wigner.Wigner_3J_All (L1, L2, 0, 0, Family, First, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for I in Family'Range loop
         Sum :=
           Sum
           + (2.0 * Num (First + I) + 1.0)
             * W_At (W, First + I)
             * Family (I)
             * Family (I);
      end loop;
   end Coupling_Sum;

   procedure Mask_Coupling
     (W      : Real_Array;
      Top    : Natural;
      Items  : in out Real_Array;
      Status : out Error)
   is
      N   : constant Natural := Top + 1;
      Sum : Long_Float;
   begin
      Coupling_Check (W, Top, Items, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for L1 in 0 .. Top loop
         for L2 in L1 .. Top loop
            Coupling_Sum (W, L1, L2, Sum, Status);
            if Status.Kind /= Ok then
               return;
            end if;
            Items (Items'First + L1 * N + L2) :=
              Real ((2.0 * Num (L2) + 1.0) / (4.0 * Pi) * Sum);
            Items (Items'First + L2 * N + L1) :=
              Real ((2.0 * Num (L1) + 1.0) / (4.0 * Pi) * Sum);
         end loop;
      end loop;
   end Mask_Coupling;

   procedure Bin_Matrix
     (M      : Real_Array;
      Top    : Natural;
      Edges  : Edge_Array;
      Items  : in out Real_Array;
      Status : out Error)
   is
      N   : constant Natural := Top + 1;
      Nb  : constant Natural :=
        (if Edges'Length >= 1 then Edges'Length - 1 else 0);
      Sum : Long_Float;
   begin
      Status := (Kind => Ok);
      if Top > Top_Max then
         Status := Bad ("top", "must be at most 1023");
         return;
      end if;
      Status := Check_Length ("m", M'Length, N * N);
      if Status.Kind = Ok then
         Status := Edges_Status (Edges, N);
      end if;
      if Status.Kind = Ok then
         Status := Check_Length ("out", Items'Length, Nb * Nb);
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for B in 0 .. Nb - 1 loop
         for C in 0 .. Nb - 1 loop
            Sum := 0.0;
            for L1 in
              Edges (Edges'First + B) .. Edges (Edges'First + B + 1) - 1
            loop
               for L2 in
                 Edges (Edges'First + C) .. Edges (Edges'First + C + 1) - 1
               loop
                  Sum := Sum + Long_Float (M (M'First + L1 * N + L2));
               end loop;
            end loop;
            Items (Items'First + B * Nb + C) :=
              Real
                (Sum
                 / Num
                     (Edges (Edges'First + B + 1) - Edges (Edges'First + B)));
         end loop;
      end loop;
   end Bin_Matrix;

   procedure Bin_Spectrum
     (C      : Real_Array;
      Edges  : Edge_Array;
      Items  : in out Real_Array;
      Status : out Error)
   is
      Nb  : constant Natural :=
        (if Edges'Length >= 1 then Edges'Length - 1 else 0);
      Sum : Long_Float;
   begin
      Status := Edges_Status (Edges, C'Length);
      if Status.Kind = Ok then
         Status := Check_Length ("out", Items'Length, Nb);
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for B in 0 .. Nb - 1 loop
         Sum := 0.0;
         for L in Edges (Edges'First + B) .. Edges (Edges'First + B + 1) - 1
         loop
            Sum := Sum + Long_Float (C (C'First + L));
         end loop;
         Items (Items'First + B) :=
           Real
             (Sum
              / Num (Edges (Edges'First + B + 1) - Edges (Edges'First + B)));
      end loop;
   end Bin_Spectrum;

   --  Index of item (R, J) of the work matrix with 2 N columns.
   function Ix (Work : Work_Array; R, J, N : Natural) return Natural
   is (Work'First + R * 2 * N + J);

   procedure Swap_Rows (Work : in out Work_Array; A, B, N : Natural) is
      T : Long_Float;
   begin
      for J in 0 .. 2 * N - 1 loop
         T := Work (Ix (Work, A, J, N));
         Work (Ix (Work, A, J, N)) := Work (Ix (Work, B, J, N));
         Work (Ix (Work, B, J, N)) := T;
      end loop;
   end Swap_Rows;

   procedure Clear_Column (Work : in out Work_Array; Col, N : Natural) is
      F : Long_Float;
   begin
      for R in 0 .. N - 1 loop
         if R /= Col then
            F := Work (Ix (Work, R, Col, N));
            for J in 0 .. 2 * N - 1 loop
               Work (Ix (Work, R, J, N)) :=
                 Work (Ix (Work, R, J, N)) - F * Work (Ix (Work, Col, J, N));
            end loop;
         end if;
      end loop;
   end Clear_Column;

   procedure Eliminate
     (Work : in out Work_Array;
      N    : Natural;
      Tiny : Long_Float;
      Ok   : out Boolean)
   is
      Best     : Natural;
      Best_Abs : Long_Float;
      Pivot    : Long_Float;
   begin
      Ok := True;
      for Col in 0 .. N - 1 loop
         Best := Col;
         Best_Abs := 0.0;
         for R in Col .. N - 1 loop
            if abs Work (Ix (Work, R, Col, N)) > Best_Abs then
               Best_Abs := abs Work (Ix (Work, R, Col, N));
               Best := R;
            end if;
         end loop;
         if not (Best_Abs > Tiny) then
            Ok := False;
            return;
         end if;
         if Best /= Col then
            Swap_Rows (Work, Best, Col, N);
         end if;
         Pivot := Work (Ix (Work, Col, Col, N));
         for J in 0 .. 2 * N - 1 loop
            Work (Ix (Work, Col, J, N)) := Work (Ix (Work, Col, J, N)) / Pivot;
         end loop;
         Clear_Column (Work, Col, N);
      end loop;
   end Eliminate;

   Unsolvable : constant String :=
     "the coupling matrix cannot be solved: use wider bins";

   procedure Load
     (K      : Real_Array;
      N      : Natural;
      Work   : in out Work_Array;
      Scale  : out Long_Float;
      Norm_K : out Long_Float)
   is
      Row_Sum : Long_Float;
      A       : Long_Float;
   begin
      Scale := 0.0;
      Norm_K := 0.0;
      for I in 0 .. N - 1 loop
         Row_Sum := 0.0;
         for J in 0 .. 2 * N - 1 loop
            if J < N then
               A := Long_Float (K (K'First + I * N + J));
               Scale := Long_Float'Max (Scale, abs A);
               Row_Sum := Row_Sum + abs A;
               Work (Ix (Work, I, J, N)) := A;
            elsif J - N = I then
               Work (Ix (Work, I, J, N)) := 1.0;
            else
               Work (Ix (Work, I, J, N)) := 0.0;
            end if;
         end loop;
         Norm_K := Long_Float'Max (Norm_K, Row_Sum);
      end loop;
   end Load;

   function Inverse_Norm (Work : Work_Array; N : Natural) return Long_Float is
      Result : Long_Float := 0.0;
      S      : Long_Float;
   begin
      for I in 0 .. N - 1 loop
         S := 0.0;
         for J in N .. 2 * N - 1 loop
            S := S + abs Work (Ix (Work, I, J, N));
         end loop;
         Result := Long_Float'Max (Result, S);
      end loop;
      return Result;
   end Inverse_Norm;

   procedure Invert_Check
     (K : Real_Array; N : Natural; Work : Work_Array; Status : out Error) is
   begin
      Status := (Kind => Ok);
      if N < 1 then
         Status := Bad ("n", "must be at least 1");
         return;
      end if;
      Status := Check_Length ("k", K'Length, N * N);
      if Status.Kind = Ok then
         Status := Check_Length ("work", Work'Length, Decouple_Work_Len (N));
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for V of K loop
         if not Finite (V) then
            Status := Bad ("k", "must be finite");
            return;
         end if;
      end loop;
   end Invert_Check;

   Eps : constant Long_Float := 2.0**(-52);

   procedure Invert
     (K      : Real_Array;
      N      : Natural;
      Work   : in out Work_Array;
      Status : out Error)
   is
      Scale  : Long_Float;
      Norm_K : Long_Float;
      Good   : Boolean;
   begin
      Invert_Check (K, N, Work, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Load (K, N, Work, Scale, Norm_K);
      Eliminate (Work, N, Num (N) * Eps * Scale, Good);
      if not Good or else Norm_K * Inverse_Norm (Work, N) * Sqrt (Eps) > 1.0
      then
         Status := Bad ("k", Unsolvable);
      end if;
   end Invert;

   procedure Decouple
     (K      : Real_Array;
      N      : Natural;
      C      : Real_Array;
      Work   : in out Work_Array;
      Items  : in out Real_Array;
      Status : out Error)
   is
      Sum : Long_Float;
   begin
      Status := Check_Length ("c", C'Length, N);
      if Status.Kind = Ok then
         Status := Check_Length ("out", Items'Length, N);
      end if;
      if Status.Kind = Ok then
         Invert (K, N, Work, Status);
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         Sum := 0.0;
         for J in 0 .. N - 1 loop
            Sum :=
              Sum
              + Work (Ix (Work, I, N + J, N)) * Long_Float (C (C'First + J));
         end loop;
         Items (Items'First + I) := Real (Sum);
      end loop;
   end Decouple;

   procedure Decouple_U
     (K           : Real_Array;
      N           : Natural;
      C           : Real_Array;
      Std_Dev     : Real_Array;
      Work        : in out Work_Array;
      Items       : in out Real_Array;
      Uncertainty : in out Real_Array;
      Status      : out Error)
   is
      V : Long_Float;
      P : Long_Float;
   begin
      Status := Check_Length ("std_dev", Std_Dev'Length, N);
      if Status.Kind = Ok then
         Status := Check_Length ("uncertainty", Uncertainty'Length, N);
      end if;
      if Status.Kind = Ok then
         for S of Std_Dev loop
            if not Finite (S) or else S < 0.0 then
               Status := Bad ("std_dev", "must be finite and not negative");
               exit;
            end if;
         end loop;
      end if;
      if Status.Kind = Ok then
         Decouple (K, N, C, Work, Items, Status);
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         V := 0.0;
         for J in 0 .. N - 1 loop
            P :=
              Work (Ix (Work, I, N + J, N))
              * Long_Float (Std_Dev (Std_Dev'First + J));
            V := V + P * P;
         end loop;
         Uncertainty (Uncertainty'First + I) := Real (Sqrt (V));
      end loop;
   end Decouple_U;

   function Cap_Status (Radius, Width : Real) return Error is
      R : constant Long_Float := Long_Float (Radius);
      W : constant Long_Float := Long_Float (Width);
   begin
      if not Finite (Radius) or else R <= 0.0 or else R > Pi then
         return Bad ("radius", "must be in (0, pi] radians");
      elsif not Finite (Width) or else W < 0.0 or else W > R then
         return Bad ("width", "must be in [0, radius] radians");
      end if;
      return (Kind => Ok);
   end Cap_Status;

   function Cap_Value (Theta, R, W : Long_Float) return Long_Float is
   begin
      if Theta <= R - W then
         return 1.0;
      elsif Theta >= R then
         return 0.0;
      end if;
      return (1.0 + Cos (Pi * (Theta - (R - W)) / W)) / 2.0;
   end Cap_Value;

   procedure Apodised_Cap
     (Theta, Radius, Width : Real; Result : out Real; Status : out Error) is
   begin
      Result := 0.0;
      if not Finite (Theta) or else Theta < 0.0 or else Long_Float (Theta) > Pi
      then
         Status := Bad ("theta", "must be in [0, pi] radians");
         return;
      end if;
      Status := Cap_Status (Radius, Width);
      if Status.Kind = Ok then
         Result :=
           Real
             (Cap_Value
                (Long_Float (Theta), Long_Float (Radius), Long_Float (Width)));
      end if;
   end Apodised_Cap;

   --  Adds the integral over Lo .. Hi of the cap, weighted by the column.
   procedure Add_Span
     (Lo, Hi, R, W : Long_Float;
      Xs, Ws       : Work_Array;
      Acc, Column  : in out Leg.Real_Array;
      Status       : out Error)
   is
      Mid    : constant Long_Float := (Hi + Lo) / 2.0;
      Half   : constant Long_Float := 0.5 * (Hi - Lo);
      Theta  : Long_Float;
      Weight : Long_Float;
   begin
      Status := (Kind => Ok);
      if Hi <= Lo then
         return;
      end if;
      for I in Xs'Range loop
         Theta := Mid + Half * Xs (I);
         Weight :=
           Half
           * Ws (Ws'First + I - Xs'First)
           * Sin (Theta)
           * Cap_Value (Theta, R, W);
         Leg.Column (0, Cos (Theta), Column, Status);
         if Status.Kind /= Ok then
            return;
         end if;
         for L in Acc'Range loop
            Acc (L) := Acc (L) + Weight * Column (L);
         end loop;
      end loop;
   end Add_Span;

   procedure Apodised_Cap_Spectrum
     (Radius, Width : Real;
      Top           : Natural;
      Work          : Work_Array;
      Items         : in out Real_Array;
      Status        : out Error) is
   begin
      Status := (Kind => Ok);
      if Top > 2 * Top_Max then
         Status := Bad ("top", "must be at most 2046");
         return;
      end if;
      Status := Cap_Status (Radius, Width);
      if Status.Kind = Ok then
         Status := Check_Length ("out", Items'Length, Top + 1);
      end if;
      if Status.Kind = Ok then
         Status :=
           Check_Length ("work", Work'Length, Apodised_Cap_Work_Len (Top));
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      declare
         Nodes  : constant Natural := 2 * Top + 32;
         R      : constant Long_Float := Long_Float (Radius);
         W      : constant Long_Float := Long_Float (Width);
         Xs     : Quad.Real_Array (0 .. Nodes - 1) := [others => 0.0];
         Ws     : Quad.Real_Array (0 .. Nodes - 1) := [others => 0.0];
         Acc    : Leg.Real_Array (0 .. Top) := [others => 0.0];
         Column : Leg.Real_Array (0 .. Top) := [others => 0.0];
         A      : Long_Float;
      begin
         Quad.Gauss_Legendre_Rings (Xs, Ws, Status);
         if Status.Kind /= Ok then
            return;
         end if;
         Add_Span
           (0.0,
            R - W,
            R,
            W,
            Work_Array (Xs),
            Work_Array (Ws),
            Acc,
            Column,
            Status);
         if Status.Kind = Ok then
            Add_Span
              (R - W,
               R,
               R,
               W,
               Work_Array (Xs),
               Work_Array (Ws),
               Acc,
               Column,
               Status);
         end if;
         if Status.Kind /= Ok then
            return;
         end if;
         for L in 0 .. Top loop
            A := 2.0 * Pi * Acc (L);
            Items (Items'First + L) := Real (A * A / (2.0 * Num (L) + 1.0));
         end loop;
      end;
   end Apodised_Cap_Spectrum;

end Ricemath_Sht.Masked;
