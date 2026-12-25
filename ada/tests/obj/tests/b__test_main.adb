pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_main.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_main.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E073 : Short_Integer; pragma Import (Ada, E073, "system__os_lib_E");
   E011 : Short_Integer; pragma Import (Ada, E011, "ada__exceptions_E");
   E015 : Short_Integer; pragma Import (Ada, E015, "system__soft_links_E");
   E024 : Short_Integer; pragma Import (Ada, E024, "system__exception_table_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "ada__containers_E");
   E068 : Short_Integer; pragma Import (Ada, E068, "ada__io_exceptions_E");
   E031 : Short_Integer; pragma Import (Ada, E031, "ada__numerics_E");
   E055 : Short_Integer; pragma Import (Ada, E055, "ada__strings_E");
   E057 : Short_Integer; pragma Import (Ada, E057, "ada__strings__maps_E");
   E060 : Short_Integer; pragma Import (Ada, E060, "ada__strings__maps__constants_E");
   E045 : Short_Integer; pragma Import (Ada, E045, "interfaces__c_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "system__exceptions_E");
   E084 : Short_Integer; pragma Import (Ada, E084, "system__object_reader_E");
   E050 : Short_Integer; pragma Import (Ada, E050, "system__dwarf_lines_E");
   E017 : Short_Integer; pragma Import (Ada, E017, "system__soft_links__initialize_E");
   E039 : Short_Integer; pragma Import (Ada, E039, "system__traceback__symbolic_E");
   E258 : Short_Integer; pragma Import (Ada, E258, "ada__assertions_E");
   E105 : Short_Integer; pragma Import (Ada, E105, "ada__strings__utf_encoding_E");
   E113 : Short_Integer; pragma Import (Ada, E113, "ada__tags_E");
   E103 : Short_Integer; pragma Import (Ada, E103, "ada__strings__text_buffers_E");
   E193 : Short_Integer; pragma Import (Ada, E193, "gnat_E");
   E125 : Short_Integer; pragma Import (Ada, E125, "ada__streams_E");
   E142 : Short_Integer; pragma Import (Ada, E142, "system__file_control_block_E");
   E141 : Short_Integer; pragma Import (Ada, E141, "system__finalization_root_E");
   E139 : Short_Integer; pragma Import (Ada, E139, "ada__finalization_E");
   E138 : Short_Integer; pragma Import (Ada, E138, "system__file_io_E");
   E188 : Short_Integer; pragma Import (Ada, E188, "system__storage_pools_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "system__finalization_masters_E");
   E260 : Short_Integer; pragma Import (Ada, E260, "system__storage_pools__subpools_E");
   E178 : Short_Integer; pragma Import (Ada, E178, "ada__calendar_E");
   E134 : Short_Integer; pragma Import (Ada, E134, "ada__text_io_E");
   E190 : Short_Integer; pragma Import (Ada, E190, "system__pool_global_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "aunit_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "aunit__memory_E");
   E168 : Short_Integer; pragma Import (Ada, E168, "aunit__memory__utils_E");
   E165 : Short_Integer; pragma Import (Ada, E165, "ada_containers__aunit_lists_E");
   E184 : Short_Integer; pragma Import (Ada, E184, "aunit__tests_E");
   E172 : Short_Integer; pragma Import (Ada, E172, "aunit__time_measure_E");
   E170 : Short_Integer; pragma Import (Ada, E170, "aunit__test_results_E");
   E163 : Short_Integer; pragma Import (Ada, E163, "aunit__assertions_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "aunit__test_filters_E");
   E161 : Short_Integer; pragma Import (Ada, E161, "aunit__simple_test_cases_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "aunit__reporter_E");
   E206 : Short_Integer; pragma Import (Ada, E206, "aunit__reporter__text_E");
   E216 : Short_Integer; pragma Import (Ada, E216, "aunit__test_cases_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "aunit__test_suites_E");
   E212 : Short_Integer; pragma Import (Ada, E212, "aunit__run_E");
   E268 : Short_Integer; pragma Import (Ada, E268, "fixture_reader_E");
   E270 : Short_Integer; pragma Import (Ada, E270, "replay_E");
   E252 : Short_Integer; pragma Import (Ada, E252, "ricemath_sht__float_ops_E");
   E254 : Short_Integer; pragma Import (Ada, E254, "ricemath_sht__legendre_E");
   E266 : Short_Integer; pragma Import (Ada, E266, "legendre_tests_E");
   E224 : Short_Integer; pragma Import (Ada, E224, "ricemath_example_E");
   E218 : Short_Integer; pragma Import (Ada, E218, "docs_tests_E");
   E278 : Short_Integer; pragma Import (Ada, E278, "ricemath_sht__quadrature_E");
   E288 : Short_Integer; pragma Import (Ada, E288, "ricemath_sht__rings_api_E");
   E292 : Short_Integer; pragma Import (Ada, E292, "ricemath_sht__rotation_E");
   E296 : Short_Integer; pragma Import (Ada, E296, "ricemath_sht__spin_E");
   E300 : Short_Integer; pragma Import (Ada, E300, "ricemath_sht__uncertainty_E");
   E304 : Short_Integer; pragma Import (Ada, E304, "ricemath_sht__vector_E");
   E280 : Short_Integer; pragma Import (Ada, E280, "ricemath_sht__wigner_3j_E");
   E276 : Short_Integer; pragma Import (Ada, E276, "ricemath_sht__masked_E");
   E272 : Short_Integer; pragma Import (Ada, E272, "masked_tests_E");
   E282 : Short_Integer; pragma Import (Ada, E282, "ricemath_tests_E");
   E286 : Short_Integer; pragma Import (Ada, E286, "rings_tests_E");
   E290 : Short_Integer; pragma Import (Ada, E290, "rotation_tests_E");
   E294 : Short_Integer; pragma Import (Ada, E294, "spin_tests_E");
   E298 : Short_Integer; pragma Import (Ada, E298, "uncertainty_tests_E");
   E302 : Short_Integer; pragma Import (Ada, E302, "vector_tests_E");
   E306 : Short_Integer; pragma Import (Ada, E306, "wigner_tests_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      E306 := E306 - 1;
      declare
         procedure F1;
         pragma Import (Ada, F1, "wigner_tests__finalize_spec");
      begin
         F1;
      end;
      E302 := E302 - 1;
      declare
         procedure F2;
         pragma Import (Ada, F2, "vector_tests__finalize_spec");
      begin
         F2;
      end;
      E298 := E298 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "uncertainty_tests__finalize_spec");
      begin
         F3;
      end;
      E294 := E294 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "spin_tests__finalize_spec");
      begin
         F4;
      end;
      E290 := E290 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "rotation_tests__finalize_spec");
      begin
         F5;
      end;
      E286 := E286 - 1;
      declare
         procedure F6;
         pragma Import (Ada, F6, "rings_tests__finalize_spec");
      begin
         F6;
      end;
      E282 := E282 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "ricemath_tests__finalize_spec");
      begin
         F7;
      end;
      E272 := E272 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "masked_tests__finalize_spec");
      begin
         F8;
      end;
      declare
         procedure F9;
         pragma Import (Ada, F9, "docs_tests__finalize_body");
      begin
         E218 := E218 - 1;
         F9;
      end;
      declare
         procedure F10;
         pragma Import (Ada, F10, "docs_tests__finalize_spec");
      begin
         F10;
      end;
      E266 := E266 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "legendre_tests__finalize_spec");
      begin
         F11;
      end;
      E270 := E270 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "replay__finalize_spec");
      begin
         F12;
      end;
      E268 := E268 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "fixture_reader__finalize_spec");
      begin
         F13;
      end;
      E214 := E214 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "aunit__test_suites__finalize_spec");
      begin
         F14;
      end;
      E216 := E216 - 1;
      declare
         procedure F15;
         pragma Import (Ada, F15, "aunit__test_cases__finalize_spec");
      begin
         F15;
      end;
      E206 := E206 - 1;
      declare
         procedure F16;
         pragma Import (Ada, F16, "aunit__reporter__text__finalize_spec");
      begin
         F16;
      end;
      E159 := E159 - 1;
      E161 := E161 - 1;
      declare
         procedure F17;
         pragma Import (Ada, F17, "aunit__simple_test_cases__finalize_spec");
      begin
         F17;
      end;
      declare
         procedure F18;
         pragma Import (Ada, F18, "aunit__test_filters__finalize_spec");
      begin
         F18;
      end;
      E163 := E163 - 1;
      declare
         procedure F19;
         pragma Import (Ada, F19, "aunit__assertions__finalize_spec");
      begin
         F19;
      end;
      E170 := E170 - 1;
      declare
         procedure F20;
         pragma Import (Ada, F20, "aunit__test_results__finalize_spec");
      begin
         F20;
      end;
      declare
         procedure F21;
         pragma Import (Ada, F21, "aunit__tests__finalize_spec");
      begin
         E184 := E184 - 1;
         F21;
      end;
      E190 := E190 - 1;
      declare
         procedure F22;
         pragma Import (Ada, F22, "system__pool_global__finalize_spec");
      begin
         F22;
      end;
      E134 := E134 - 1;
      declare
         procedure F23;
         pragma Import (Ada, F23, "ada__text_io__finalize_spec");
      begin
         F23;
      end;
      E260 := E260 - 1;
      declare
         procedure F24;
         pragma Import (Ada, F24, "system__storage_pools__subpools__finalize_spec");
      begin
         F24;
      end;
      E186 := E186 - 1;
      declare
         procedure F25;
         pragma Import (Ada, F25, "system__finalization_masters__finalize_spec");
      begin
         F25;
      end;
      declare
         procedure F26;
         pragma Import (Ada, F26, "system__file_io__finalize_body");
      begin
         E138 := E138 - 1;
         F26;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E024 := E024 + 1;
      Ada.Containers'Elab_Spec;
      E040 := E040 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E068 := E068 + 1;
      Ada.Numerics'Elab_Spec;
      E031 := E031 + 1;
      Ada.Strings'Elab_Spec;
      E055 := E055 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E057 := E057 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E060 := E060 + 1;
      Interfaces.C'Elab_Spec;
      E045 := E045 + 1;
      System.Exceptions'Elab_Spec;
      E025 := E025 + 1;
      System.Object_Reader'Elab_Spec;
      E084 := E084 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E050 := E050 + 1;
      System.Os_Lib'Elab_Body;
      E073 := E073 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E017 := E017 + 1;
      E015 := E015 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E039 := E039 + 1;
      E011 := E011 + 1;
      Ada.Assertions'Elab_Spec;
      E258 := E258 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E105 := E105 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E113 := E113 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E103 := E103 + 1;
      Gnat'Elab_Spec;
      E193 := E193 + 1;
      Ada.Streams'Elab_Spec;
      E125 := E125 + 1;
      System.File_Control_Block'Elab_Spec;
      E142 := E142 + 1;
      System.Finalization_Root'Elab_Spec;
      E141 := E141 + 1;
      Ada.Finalization'Elab_Spec;
      E139 := E139 + 1;
      System.File_Io'Elab_Body;
      E138 := E138 + 1;
      System.Storage_Pools'Elab_Spec;
      E188 := E188 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E186 := E186 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E260 := E260 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E178 := E178 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E134 := E134 + 1;
      System.Pool_Global'Elab_Spec;
      E190 := E190 + 1;
      E121 := E121 + 1;
      E119 := E119 + 1;
      E168 := E168 + 1;
      E165 := E165 + 1;
      Aunit.Tests'Elab_Spec;
      E184 := E184 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E172 := E172 + 1;
      Aunit.Test_Results'Elab_Spec;
      E170 := E170 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E163 := E163 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E161 := E161 + 1;
      E159 := E159 + 1;
      Aunit.Reporter'Elab_Spec;
      E123 := E123 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E206 := E206 + 1;
      Aunit.Test_Cases'Elab_Spec;
      E216 := E216 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E214 := E214 + 1;
      E212 := E212 + 1;
      Fixture_Reader'Elab_Spec;
      E268 := E268 + 1;
      Replay'Elab_Spec;
      E270 := E270 + 1;
      E252 := E252 + 1;
      E254 := E254 + 1;
      Legendre_Tests'Elab_Spec;
      Legendre_Tests'Elab_Body;
      E266 := E266 + 1;
      E224 := E224 + 1;
      Docs_Tests'Elab_Spec;
      Docs_Tests'Elab_Body;
      E218 := E218 + 1;
      E278 := E278 + 1;
      E288 := E288 + 1;
      E292 := E292 + 1;
      E296 := E296 + 1;
      E300 := E300 + 1;
      E304 := E304 + 1;
      E280 := E280 + 1;
      E276 := E276 + 1;
      Masked_Tests'Elab_Spec;
      Masked_Tests'Elab_Body;
      E272 := E272 + 1;
      Ricemath_Tests'Elab_Spec;
      Ricemath_Tests'Elab_Body;
      E282 := E282 + 1;
      Rings_Tests'Elab_Spec;
      Rings_Tests'Elab_Body;
      E286 := E286 + 1;
      Rotation_Tests'Elab_Spec;
      Rotation_Tests'Elab_Body;
      E290 := E290 + 1;
      Spin_Tests'Elab_Spec;
      Spin_Tests'Elab_Body;
      E294 := E294 + 1;
      Uncertainty_Tests'Elab_Spec;
      Uncertainty_Tests'Elab_Body;
      E298 := E298 + 1;
      Vector_Tests'Elab_Spec;
      Vector_Tests'Elab_Body;
      E302 := E302 + 1;
      Wigner_Tests'Elab_Spec;
      Wigner_Tests'Elab_Body;
      E306 := E306 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_main");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-generic_real.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-float_ops.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-instances.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-legendre.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/legendre_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/ricemath_example.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/docs_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-quadrature.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-rings_api.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-rotation.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-spin.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-uncertainty.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-vector.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-wigner_3j.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/ricemath_sht-masked.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/masked_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/ricemath_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/rings_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/rotation_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/spin_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/uncertainty_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/vector_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/wigner_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/test_main.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/tests/obj/tests/
   --   -L/usr/lib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-162976-7ad8516ad59b409e9a2f53f7f9f89b8d/demand-8c42c027b1a0433f85e2917987bd0812-20261225-035826/work/ada/obj/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -lm
   --   -ldl
--  END Object file/option list   

end ada_main;
