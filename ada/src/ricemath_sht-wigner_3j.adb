with Ricemath_Sht.Float_Ops;

package body Ricemath_Sht.Wigner_3J
  with SPARK_Mode => Off  --  Floating-point arithmetic.
is

   package D is new Ricemath_Sht.Float_Ops (Long_Float);

   Max_Degree_J : constant := 1023;
   Max_Third    : constant := 2046;
   Big          : constant Long_Float := 1.0e100;
   Tiny         : constant Long_Float := 1.0e-100;
   Pi           : constant Long_Float := 3.141592653589793;

   type Buffer is array (0 .. 2 * Max_Degree_J) of Long_Float;

   --  The constants of one family (j1, j2, m1, m2 fixed).
   type Coupling is record
      Jmin  : Natural;
      D2    : Long_Float;
      S2    : Long_Float;
      M3    : Long_Float;
      M3sq  : Long_Float;
      A     : Long_Float;
      Dm    : Long_Float;
      Start : Long_Float;
      Sign  : Long_Float;
   end record;

   function Make (J1, J2 : Natural; M1, M2 : Integer) return Coupling is
      M3   : constant Integer := -(M1 + M2);
      F1   : constant Long_Float := Long_Float (J1);
      F2   : constant Long_Float := Long_Float (J2);
      Jmin : Natural := abs (J1 - J2);
      C    : Coupling;
   begin
      Jmin := Natural'Max (Jmin, abs M3);
      C :=
        (Jmin  => Jmin,
         D2    => (F1 - F2) * (F1 - F2),
         S2    => (F1 + F2 + 1.0) * (F1 + F2 + 1.0),
         M3    => Long_Float (M3),
         M3sq  => Long_Float (M3) * Long_Float (M3),
         A     => F1 * (F1 + 1.0) - F2 * (F2 + 1.0),
         Dm    => Long_Float (M2 - M1),
         Start => 0.0,
         Sign  => (if (J1 + J2 + M3) mod 2 = 1 then -1.0 else 1.0));
      if J1 /= 0 then
         C.Start := Long_Float (M1) / D.Sqrt (F1 * (F1 + 1.0));
      end if;
      return C;
   end Make;

   function E (C : Coupling; J : Long_Float) return Long_Float is
      Q : constant Long_Float := J * J;
   begin
      return
        D.Sqrt (Long_Float'Max ((Q - C.D2) * (C.S2 - Q) * (Q - C.M3sq), 0.0));
   end E;

   function F (C : Coupling; J : Long_Float) return Long_Float
   is ((2.0 * J + 1.0) * (J * (J + 1.0) * C.Dm - C.A * C.M3));

   function Up (C : Coupling; J, Cur, Prev : Long_Float) return Long_Float
   is (-(F (C, J) * Cur + (J + 1.0) * E (C, J) * Prev) / (J * E (C, J + 1.0)));

   function Down (C : Coupling; J, Cur, Next : Long_Float) return Long_Float
   is (-(F (C, J) * Cur + J * E (C, J + 1.0) * Next) / ((J + 1.0) * E (C, J)));

   function Oscillates (C : Coupling; J : Long_Float) return Boolean is
      Fj : constant Long_Float := F (C, J);
   begin
      return Fj * Fj < 4.0 * J * (J + 1.0) * E (C, J) * E (C, J + 1.0);
   end Oscillates;

   function Next_Up
     (C : Coupling; I : Natural; Cur, Prev : Long_Float) return Long_Float is
   begin
      if I = 0 and then C.Jmin = 0 then
         return C.Start;
      end if;
      return Up (C, Long_Float (C.Jmin + I), Cur, Prev);
   end Next_Up;

   --  Multiplies Buf (From .. To - 1) by Factor, to the end of Buf.
   procedure Scale
     (Buf : in out Buffer; From, To : Integer; Factor : Long_Float) is
   begin
      for I in Integer'Max (From, 0) .. Integer'Min (To, Buf'Last + 1) - 1 loop
         Buf (I) := Buf (I) * Factor;
      end loop;
   end Scale;

   procedure Forward (C : Coupling; Buf : in out Buffer; N : Positive) is
      Prev : Long_Float := 0.0;
      Cur  : Long_Float := 1.0;
      Next : Long_Float;
   begin
      Buf (0) := Cur;
      for I in 0 .. N - 2 loop
         Next := Next_Up (C, I, Cur, Prev);
         Prev := Cur;
         Cur := Next;
         if abs Cur > Big then
            Scale (Buf, 0, I + 1, Tiny);
            Cur := Cur * Tiny;
            Prev := Prev * Tiny;
         end if;
         Buf (I + 1) := Cur;
      end loop;
   end Forward;

   procedure Backward (C : Coupling; Buf : in out Buffer; N, Kc : Positive) is
      Next : Long_Float := 0.0;
      Cur  : Long_Float := 1.0;
      Prev : Long_Float;
   begin
      Buf (N - 1) := Cur;
      for I in reverse Kc .. N - 1 loop
         Prev := Down (C, Long_Float (C.Jmin + I), Cur, Next);
         Next := Cur;
         Cur := Prev;
         Buf (I - 1) := Cur;
         if abs Cur > Big then
            Scale (Buf, I - 1, N, Tiny);
            Cur := Cur * Tiny;
            Next := Next * Tiny;
         end if;
      end loop;
   end Backward;

   type Triple is array (0 .. 2) of Long_Float;

   procedure Upward
     (C : Coupling; Buf : in out Buffer; Fw : in out Triple; Kc : Positive)
   is
      Base : constant Integer := Kc - 1;
      Prev : Long_Float := 0.0;
      Cur  : Long_Float := 1.0;
      Next : Long_Float;

      procedure Store (I : Natural; V : Long_Float) is
      begin
         if I < Base then
            Buf (I) := V;
         elsif I - Base < 3 then
            Fw (I - Base) := V;
         end if;
      end Store;
   begin
      Store (0, Cur);
      for I in 0 .. Kc loop
         Next := Next_Up (C, I, Cur, Prev);
         Prev := Cur;
         Cur := Next;
         if abs Cur > Big then
            Scale (Buf, 0, Integer'Min (I + 1, Base), Tiny);
            for K in Fw'Range loop
               Fw (K) := Fw (K) * Tiny;
            end loop;
            Cur := Cur * Tiny;
            Prev := Prev * Tiny;
         end if;
         Store (I + 1, Cur);
      end loop;
   end Upward;

   procedure Joined (C : Coupling; Buf : in out Buffer; N, Kc : Positive) is
      Fw     : Triple := [others => 0.0];
      Base   : constant Integer := Kc - 1;
      Best_W : Long_Float := 0.0;
      Best_F : Long_Float := 1.0;
      W      : Long_Float;
   begin
      Backward (C, Buf, N, Kc);
      Upward (C, Buf, Fw, Kc);
      for O in Fw'Range loop
         W := abs Fw (O) * abs Buf (Base + O);
         if W > Best_W then
            Best_W := W;
            Best_F := Buf (Base + O) / Fw (O);
         end if;
      end loop;
      Scale (Buf, 0, Base, Best_F);
   end Joined;

   procedure Normalise (C : Coupling; Buf : in out Buffer; N : Positive) is
      Sum    : Long_Float := 0.0;
      Factor : Long_Float;
   begin
      for I in 0 .. N - 1 loop
         Sum :=
           Sum + (2.0 * Long_Float (C.Jmin + I) + 1.0) * Buf (I) * Buf (I);
      end loop;
      Factor := 1.0 / D.Sqrt (Sum);
      if (Buf (N - 1) < 0.0) /= (C.Sign < 0.0) then
         Factor := -Factor;
      end if;
      Scale (Buf, 0, N, Factor);
   end Normalise;

   --  Fills Buf with the symbols for j3 = jmin .. j1 + j2. The arguments
   --  must be valid.
   procedure Fill
     (J1, J2 : Natural;
      M1, M2 : Integer;
      Buf    : in out Buffer;
      Jmin   : out Natural;
      Count  : out Natural)
   is
      C     : constant Coupling := Make (J1, J2, M1, M2);
      Top   : constant Natural := J1 + J2;
      N     : Natural;
      A, B  : Integer := 0;
      Found : Boolean := False;
      Kc    : Integer;
   begin
      Jmin := C.Jmin;
      if C.Jmin > Top then
         Count := 0;
         return;
      end if;
      N := Top - C.Jmin + 1;
      Count := N;
      if N = 1 then
         Buf (0) := C.Sign / D.Sqrt (2.0 * Long_Float (C.Jmin) + 1.0);
         return;
      end if;
      for I in 0 .. N - 1 loop
         if Oscillates (C, Long_Float (C.Jmin + I)) then
            if not Found then
               A := I;
            end if;
            B := I;
            Found := True;
         end if;
      end loop;
      if Found and then N >= 4 then
         Kc := Integer'Min (Integer'Max ((A + B) / 2, 1), N - 2);
         Joined (C, Buf, N, Kc);
      else
         Forward (C, Buf, N);
      end if;
      Normalise (C, Buf, N);
      if M1 = 0 and then M2 = 0 then
         for I in 0 .. N - 1 loop
            if (J1 + J2 + C.Jmin + I) mod 2 = 1 then
               Buf (I) := 0.0;
            end if;
         end loop;
      end if;
   end Fill;

   function Bad_Order (J : Natural; M : Integer) return Boolean
   is (abs M > J);

   function Bad_Degree (J, Limit : Natural) return Boolean
   is (J > Limit);

   Order_Reason  : constant String := "the order must satisfy |m| <= j";
   Degree_Reason : constant String := "exceeds supported degree";

   procedure Check_Family
     (J1, J2 : Natural; M1, M2 : Integer; Status : out Error) is
   begin
      Status := (Kind => Ok);
      if Bad_Degree (J1, Max_Degree_J) then
         Status := Invalid_Input_Error ("j1", Degree_Reason);
      elsif Bad_Degree (J2, Max_Degree_J) then
         Status := Invalid_Input_Error ("j2", Degree_Reason);
      elsif Bad_Order (J1, M1) then
         Status := Invalid_Input_Error ("m1", Order_Reason);
      elsif Bad_Order (J2, M2) then
         Status := Invalid_Input_Error ("m2", Order_Reason);
      end if;
   end Check_Family;

   procedure Check_All
     (J1, J2, J3 : Natural;
      M1, M2, M3 : Integer;
      Names      : String;
      Status     : out Error)
   is
      --  Names holds the prefix letter: "j" or "l".
      P : constant String := Names;
   begin
      Status := (Kind => Ok);
      if Bad_Degree (J1, Max_Degree_J) then
         Status := Invalid_Input_Error (P & "1", Degree_Reason);
      elsif Bad_Degree (J2, Max_Degree_J) then
         Status := Invalid_Input_Error (P & "2", Degree_Reason);
      elsif Bad_Degree (J3, Max_Third) then
         Status := Invalid_Input_Error (P & "3", Degree_Reason);
      elsif Bad_Order (J1, M1) then
         Status := Invalid_Input_Error ("m1", Order_Reason);
      elsif Bad_Order (J2, M2) then
         Status := Invalid_Input_Error ("m2", Order_Reason);
      elsif Bad_Order (J3, M3) then
         Status := Invalid_Input_Error ("m3", Order_Reason);
      end if;
   end Check_All;

   function Forbidden
     (J1, J2, J3 : Natural; M1, M2, M3 : Integer) return Boolean
   is (M1 + M2 + M3 /= 0 or else J3 < abs (J1 - J2) or else J3 > J1 + J2);

   --  The symbol for valid, allowed arguments.
   function Symbol (J1, J2, J3 : Natural; M1, M2 : Integer) return Long_Float
   is
      Buf         : Buffer := [others => 0.0];
      Jmin, Count : Natural;
   begin
      Fill (J1, J2, M1, M2, Buf, Jmin, Count);
      if J3 < Jmin then
         return 0.0;
      end if;
      return Buf (J3 - Jmin);
   end Symbol;

   procedure Wigner_3J
     (J1, J2, J3 : Natural;
      M1, M2, M3 : Integer;
      Value      : out Real;
      Status     : out Error) is
   begin
      Value := 0.0;
      Check_All (J1, J2, J3, M1, M2, M3, "j", Status);
      if Status.Kind /= Ok then
         return;
      end if;
      if Forbidden (J1, J2, J3, M1, M2, M3)
        or else (M1 = 0
                 and then M2 = 0
                 and then M3 = 0
                 and then (J1 + J2 + J3) mod 2 = 1)
      then
         return;
      end if;
      Value := Real (Symbol (J1, J2, J3, M1, M2));
   end Wigner_3J;

   procedure Wigner_3J_Range
     (J1, J2 : Natural;
      M1, M2 : Integer;
      J3_Min : out Natural;
      Count  : out Natural;
      Status : out Error) is
   begin
      J3_Min := 0;
      Count := 0;
      Check_Family (J1, J2, M1, M2, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      J3_Min := Natural'Max (abs (J1 - J2), abs (M1 + M2));
      Count := (if J1 + J2 + 1 > J3_Min then J1 + J2 + 1 - J3_Min else 0);
   end Wigner_3J_Range;

   procedure Wigner_3J_All
     (J1, J2 : Natural;
      M1, M2 : Integer;
      Items  : in out Real_Array;
      J3_Min : out Natural;
      Status : out Error)
   is
      Count     : Natural;
      Buf       : Buffer := [others => 0.0];
      Jm, Dummy : Natural;
   begin
      Wigner_3J_Range (J1, J2, M1, M2, J3_Min, Count, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      if Items'Length /= Count then
         Status := Length_Error ("out", Count, Items'Length);
         return;
      end if;
      Fill (J1, J2, M1, M2, Buf, Jm, Dummy);
      for I in 0 .. Count - 1 loop
         Items (Items'First + I) := Real (Buf (I));
      end loop;
   end Wigner_3J_All;

   procedure Clebsch_Gordan
     (J1     : Natural;
      M1     : Integer;
      J2     : Natural;
      M2     : Integer;
      J      : Natural;
      M      : Integer;
      Value  : out Real;
      Status : out Error)
   is
      Phase : Long_Float;
   begin
      Value := 0.0;
      Status := (Kind => Ok);
      if Bad_Degree (J1, Max_Degree_J) then
         Status := Invalid_Input_Error ("j1", Degree_Reason);
      elsif Bad_Degree (J2, Max_Degree_J) then
         Status := Invalid_Input_Error ("j2", Degree_Reason);
      elsif Bad_Degree (J, Max_Third) then
         Status := Invalid_Input_Error ("j", Degree_Reason);
      elsif Bad_Order (J1, M1) then
         Status := Invalid_Input_Error ("m1", Order_Reason);
      elsif Bad_Order (J2, M2) then
         Status := Invalid_Input_Error ("m2", Order_Reason);
      elsif Bad_Order (J, M) then
         Status := Invalid_Input_Error ("m", Order_Reason);
      end if;
      if Status.Kind /= Ok or else Forbidden (J1, J2, J, M1, M2, -M) then
         return;
      end if;
      Phase := (if (J1 + J2 + abs M) mod 2 = 1 then -1.0 else 1.0);
      Value :=
        Real
          (Phase
           * D.Sqrt (2.0 * Long_Float (J) + 1.0)
           * Symbol (J1, J2, J, M1, M2));
   end Clebsch_Gordan;

   procedure Gaunt
     (L1, L2, L3 : Natural;
      M1, M2, M3 : Integer;
      Value      : out Real;
      Status     : out Error)
   is
      Root : Long_Float;
   begin
      Value := 0.0;
      Check_All (L1, L2, L3, M1, M2, M3, "l", Status);
      if Status.Kind /= Ok
        or else Forbidden (L1, L2, L3, M1, M2, M3)
        or else (L1 + L2 + L3) mod 2 = 1
      then
         return;
      end if;
      Root :=
        D.Sqrt
          (Long_Float (2 * L1 + 1)
           * Long_Float (2 * L2 + 1)
           * Long_Float (2 * L3 + 1)
           / (4.0 * Pi));
      Value :=
        Real (Root * Symbol (L1, L2, L3, 0, 0) * Symbol (L1, L2, L3, M1, M2));
   end Gaunt;

end Ricemath_Sht.Wigner_3J;
