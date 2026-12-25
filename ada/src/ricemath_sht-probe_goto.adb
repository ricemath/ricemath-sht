package body Ricemath_Sht.Probe_Goto is
   procedure Run (N : in out Integer) is
   begin
      <<Again>>
      N := N + 1;
      if N < 3 then
         goto Again;
      end if;
   end Run;
end Ricemath_Sht.Probe_Goto;
