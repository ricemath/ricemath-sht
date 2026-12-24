with Ricemath_Sht.Float_Ops;

package body Ricemath_Sht.Rings_Api
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package D is new Ricemath_Sht.Float_Ops (Long_Float);

   Pi : constant Long_Float := 3.141592653589793;

   function Endpoint (N : Natural) return Long_Float is
      Square : constant Long_Float := Long_Float (N) * Long_Float (N);
   begin
      if N mod 2 = 0 then
         return 1.0 / (Square - 1.0);
      end if;
      return 1.0 / Square;
   end Endpoint;

   function Cosine_Sum
     (N : Natural; Angle : Long_Float; Endpoints : Boolean) return Long_Float
   is
      Sum       : Long_Float := 1.0;
      Frequency : Long_Float;
      Factor    : Long_Float;
   begin
      for K in 1 .. N / 2 loop
         Frequency := 2.0 * Long_Float (K);
         Factor := (if Endpoints and then 2 * K = N then 1.0 else 2.0);
         Sum :=
           Sum
           - Factor
             * D.Cos (Frequency * Angle)
             / (Frequency * Frequency - 1.0);
      end loop;
      return 2.0 * Sum / Long_Float (N);
   end Cosine_Sum;

   function Clenshaw_Curtis (N, J : Natural) return Long_Float is
   begin
      if J = 0 or else J = N then
         return Endpoint (N);
      end if;
      return Cosine_Sum (N, Pi * Long_Float (J) / Long_Float (N), True);
   end Clenshaw_Curtis;

   --  The angle and the weight of ring J of an equiangular family of N
   --  rings.
   procedure Node
     (Family : Ring_Family;
      N, J   : Natural;
      Angle  : out Long_Float;
      Weight : out Long_Float)
   is
      Jf   : constant Long_Float := Long_Float (J);
      Nf   : constant Long_Float := Long_Float (N);
      Sign : Long_Float;
      Fact : Long_Float;
   begin
      case Family is
         when Clenshaw_Curtis =>
            Angle := Pi * Jf / Long_Float (N - 1);
            Weight := Clenshaw_Curtis (N - 1, J);

         when Fejer           =>
            Angle := Pi * (Jf + 0.5) / Nf;
            Weight := Cosine_Sum (N, Angle, False);

         when others          =>
            Angle := Pi * Jf / Nf;
            --  Remove the south endpoint of the (n+1)-node Clenshaw-Curtis
            --  rule. Its alternating null vector has zero moments below
            --  degree n.
            Sign := (if (N + J) mod 2 = 0 then 1.0 else -1.0);
            Fact := (if J = 0 then 1.0 else 2.0);
            Weight := Clenshaw_Curtis (N, J) - Sign * Fact * Endpoint (N);
      end case;
   end Node;

   procedure Ring_Weights
     (Ring_Set : Rings;
      Cosines  : in out Real_Array;
      Weights  : in out Real_Array;
      Status   : out Error)
   is
      Count : constant Natural := Ring_Set.Count;
      Angle : Long_Float;
      W     : Long_Float;
   begin
      if Count = 0 or else Count > 65535 then
         Status := Invalid_Input_Error ("rings", "count must be 1 to 65535");
         return;
      end if;
      if Ring_Set.Family = Clenshaw_Curtis and then Count = 1 then
         Status :=
           Invalid_Input_Error ("rings", "Clenshaw-Curtis needs both poles");
         return;
      end if;
      if Cosines'Length /= Count then
         Status := Length_Error ("cosines", Count, Cosines'Length);
         return;
      end if;
      if Weights'Length /= Count then
         Status := Length_Error ("weights", Count, Weights'Length);
         return;
      end if;
      if Ring_Set.Family = Gauss_Legendre then
         Q.Gauss_Legendre_Rings (Cosines, Weights, Status);
         return;
      end if;
      for J in 0 .. Count - 1 loop
         Node (Ring_Set.Family, Count, J, Angle, W);
         Cosines (Cosines'First + J) := Real (D.Cos (Angle));
         Weights (Weights'First + J) := Real (W);
      end loop;
      Status := (Kind => Ok);
   end Ring_Weights;

end Ricemath_Sht.Rings_Api;
