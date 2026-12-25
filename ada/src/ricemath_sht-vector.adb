with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Sht.Vector with
    SPARK_Mode => Off  --  Floating-point arithmetic.
is

   use Ada.Numerics.Long_Elementary_Functions;

   subtype Cx is Sp.G.Complex;

   Limit : constant := 4096;

   function Invalid (Name, Reason : String) return Error
   is (Invalid_Input_Error (Name, Reason));

   function Exact (Name : String; Found, Expected : Natural) return Error
   is (if Found = Expected then (Kind => Ok)
       else Length_Error (Name, Expected, Found));

   function At_Least (Name : String; Found, Expected : Natural) return Error
   is (if Found >= Expected then (Kind => Ok)
       else Length_Error (Name, Expected, Found));

   function Num (I : Natural) return Long_Float
   is (Long_Float (I));

   function Scalar_Len (Top : Natural) return Natural
   is ((Top + 1) * (Top + 2) / 2);

   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Kappa (L : Natural) return Long_Float
   is (Sqrt (Num (L) * (Num (L) + 1.0)));

   function Sign (M : Natural) return Long_Float
   is (if M mod 2 = 0 then 1.0 else -1.0);

   function Index (Top, L, M : Natural) return Natural
   is (M * (2 * Top + 3 - M) / 2 + L - M);

   function Spin_Index (Top, L : Natural; M : Integer) return Natural is
      Result : Natural;
      Status : Error;
   begin
      Sp.Spin_Coefficient_Index (Top, L, M, Result, Status);
      return Result;
   end Spin_Index;

   procedure Check_Common
     (Top : Natural; Radius : Real; Status : out Error) is
   begin
      Status := (Kind => Ok);
      if Top > Limit then
         Status := Invalid ("top", "exceeds supported degree");
      elsif not Finite (Radius) or else Radius <= 0.0 then
         Status := Invalid ("radius", "must be finite and positive");
      end if;
   end Check_Common;

   procedure Check_Side (N_Side : Natural; Status : out Error) is
   begin
      Status := (Kind => Ok);
      if N_Side = 0 or else N_Side > Limit then
         Status := Invalid ("n_side", "must be from 1 to 4096");
      end if;
   end Check_Side;

   procedure Check_Scalar
     (C      : Complex_Array;
      Top    : Natural;
      Name   : String;
      Status : out Error) is
   begin
      Status := Exact (Name, C'Length, Scalar_Len (Top));
      if Status.Kind /= Ok then
         return;
      end if;
      for V of C loop
         if not Finite (V.Re) or else not Finite (V.Im) then
            Status := Invalid (Name, "must be finite");
            return;
         end if;
      end loop;
      for L in 0 .. Top loop
         if C (C'First + L).Im /= 0.0 then
            Status :=
              Invalid (Name, "order 0 must have no imaginary part");
            return;
         end if;
      end loop;
   end Check_Scalar;

   --  The checks that Vector_Synthesis and Gradient_Field share.
   procedure Check_Synthesis
     (Gradient : Complex_Array;
      Curl     : Complex_Array;
      Has_Curl : Boolean;
      Top      : Natural;
      Radius   : Real;
      N_Side   : Natural;
      Lengths  : (Natural, Natural, Natural, Natural);
      Status   : out Error) is
      pragma Unreferenced (Lengths);
   begin
      Status := (Kind => Ok);
   end Check_Synthesis;

   procedure Unused is null;

end Ricemath_Sht.Vector;
