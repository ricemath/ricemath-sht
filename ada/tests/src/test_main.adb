with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Docs_Tests;
with Legendre_Tests;
with Masked_Tests;
with Ricemath_Tests;
with Rings_Tests;
with Rotation_Tests;
with Spin_Tests;
with Uncertainty_Tests;
with Vector_Tests;
with Wigner_Tests;

procedure Test_Main is
   Case_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Ricemath_Tests.Test_Case;

   Spin_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Spin_Tests.Test_Case;

   Rings_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Rings_Tests.Test_Case;

   Legendre_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Legendre_Tests.Test_Case;

   Rotation_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Rotation_Tests.Test_Case;

   Uncertainty_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Uncertainty_Tests.Test_Case;

   Wigner_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Wigner_Tests.Test_Case;

   Masked_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Masked_Tests.Test_Case;

   Vector_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Vector_Tests.Test_Case;

   Docs_Access : constant AUnit.Test_Cases.Test_Case_Access :=
     new Docs_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Case_Access);
      Result.Add_Test (Spin_Access);
      Result.Add_Test (Rings_Access);
      Result.Add_Test (Legendre_Access);
      Result.Add_Test (Rotation_Access);
      Result.Add_Test (Uncertainty_Access);
      Result.Add_Test (Wigner_Access);
      Result.Add_Test (Masked_Access);
      Result.Add_Test (Vector_Access);
      Result.Add_Test (Docs_Access);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   use type AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Run (Reporter);
begin
   if Status = AUnit.Failure then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
