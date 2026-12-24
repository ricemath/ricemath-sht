      * Checks synthesis, analysis, the _u entries, the 32-bit entries and
      * the size entries against each other and against the C results.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEST-ROUNDTRIP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "RMSHT-STATUS.cpy".
       COPY "RMSHT-GRID.cpy".
       01 COEF.
          05 CO COMP-2 OCCURS 20.
       01 BACK.
          05 BK COMP-2 OCCURS 20.
       01 MAP-A.
          05 MP COMP-2 OCCURS 64.
       01 MAP-B.
          05 MP2 COMP-2 OCCURS 64.
       01 SDEV.
          05 SG COMP-2 OCCURS 64.
       01 UNC.
          05 UN COMP-2 OCCURS 64.
       01 VARI.
          05 VR COMP-2 OCCURS 30.
       01 SCRATCH.
          05 SC COMP-2 OCCURS 2000.
       01 RINGS-F.
          05 RWT COMP-1 OCCURS 8.
       01 SCRATCH-F.
          05 SF COMP-1 OCCURS 2000.
       01 SUMW COMP-2.
       01 DIFF COMP-2.
       01 XR COMP-2.
       01 XW COMP-2.
       01 GK BINARY-LONG VALUE 0.
       01 GC BINARY-C-LONG UNSIGNED VALUE 4.
       01 GL BINARY-C-LONG UNSIGNED VALUE 8.
       01 TP BINARY-C-LONG UNSIGNED VALUE 3.
       01 NCO BINARY-C-LONG UNSIGNED VALUE 10.
       01 NMAP BINARY-C-LONG UNSIGNED VALUE 32.
       01 SL BINARY-C-LONG UNSIGNED.
       01 SL-OUT BINARY-C-LONG UNSIGNED.
       01 ONE BINARY-C-LONG UNSIGNED VALUE 1.
       01 NSD BINARY-C-LONG UNSIGNED VALUE 20.
       01 IDX BINARY-C-LONG UNSIGNED.
       01 COUNT-F BINARY-C-LONG UNSIGNED VALUE 4.
       01 L3 BINARY-C-LONG UNSIGNED VALUE 3.
       01 M2 BINARY-C-LONG UNSIGNED VALUE 2.
       01 I BINARY-LONG.
       01 RC BINARY-LONG.
       01 CHECKED BINARY-LONG VALUE 0.
       01 FAILED BINARY-LONG VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 20
              COMPUTE CO(I) = 0.1 * I
           END-PERFORM
           MOVE 0 TO CO(2) CO(4) CO(6) CO(8)
           PERFORM SIZES
           PERFORM ROUND-TRIP
           PERFORM UNCERTAINTY-ZERO
           PERFORM FLOAT-RINGS
           DISPLAY "checked " CHECKED " failed " FAILED
           IF FAILED > 0
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       SIZES.
           CALL "rmc_grid_scratch_len" USING
              BY VALUE GK GC GL BY VALUE TP
              BY REFERENCE SL-OUT BY VALUE ONE
              RETURNING RC
           MOVE SL-OUT TO SL
           PERFORM EXPECT-OK
           IF SL = 0 OR SL > 2000
              ADD 1 TO FAILED
              DISPLAY "FAIL grid_scratch_len " SL
           END-IF
           CALL "rmc_coefficient_index" USING
              BY VALUE TP L3 M2
              BY REFERENCE IDX BY VALUE ONE
              RETURNING RC
           PERFORM EXPECT-OK
           IF IDX NOT = 8
              ADD 1 TO FAILED
              DISPLAY "FAIL coefficient_index " IDX
           END-IF.

       ROUND-TRIP.
           CALL "rmc_synthesis" USING
              BY REFERENCE CO(1) BY VALUE NCO BY VALUE TP
              BY VALUE GK GC GL
              BY REFERENCE MP(1) BY VALUE NMAP
              BY REFERENCE SC(1) BY VALUE SL
              RETURNING RC
           PERFORM EXPECT-OK
           CALL "rmc_analysis" USING
              BY REFERENCE MP(1) BY VALUE NMAP
              BY VALUE GK GC GL BY VALUE TP
              BY REFERENCE BK(1) BY VALUE NCO
              BY REFERENCE SC(1) BY VALUE SL
              RETURNING RC
           PERFORM EXPECT-OK
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 20
              MOVE BK(I) TO XR
              MOVE CO(I) TO XW
              PERFORM CHECK-NEAR
           END-PERFORM.

       UNCERTAINTY-ZERO.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 20
              MOVE 0 TO SG(I)
           END-PERFORM
           CALL "rmc_synthesis_u" USING
              BY REFERENCE CO(1) BY VALUE NCO
              BY REFERENCE SG(1) BY VALUE NSD BY VALUE TP
              BY VALUE GK GC GL
              BY REFERENCE MP2(1) BY VALUE NMAP
              BY REFERENCE UN(1) BY VALUE NMAP
              BY REFERENCE SC(1) BY VALUE SL
              RETURNING RC
           PERFORM EXPECT-OK
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 32
              MOVE MP2(I) TO XR
              MOVE MP(I) TO XW
              PERFORM CHECK-NEAR
              MOVE UN(I) TO XR
              MOVE 0 TO XW
              PERFORM CHECK-NEAR
           END-PERFORM.

       FLOAT-RINGS.
           CALL "rmc_ring_weights_f32" USING
              BY VALUE GK GC GL
              BY REFERENCE RWT(1) BY VALUE COUNT-F
              BY REFERENCE RWT(5) BY VALUE COUNT-F
              RETURNING RC
           PERFORM EXPECT-OK
           MOVE 0 TO SUMW
           PERFORM VARYING I FROM 5 BY 1 UNTIL I > 8
              ADD RWT(I) TO SUMW
           END-PERFORM
           MOVE SUMW TO XR
           MOVE 2 TO XW
           PERFORM CHECK-NEAR.

       CHECK-NEAR.
           ADD 1 TO CHECKED
           IF XR = XW
              EXIT PARAGRAPH
           END-IF
           IF XR > XW
              COMPUTE DIFF = XR - XW
           ELSE
              COMPUTE DIFF = XW - XR
           END-IF
           IF DIFF > 1.0E-5
              ADD 1 TO FAILED
              DISPLAY "FAIL value " XR " want " XW
           END-IF.

       EXPECT-OK.
           ADD 1 TO CHECKED
           IF RC NOT = RM-SHT-OK
              ADD 1 TO FAILED
              DISPLAY "FAIL status " RC " after check " CHECKED
           END-IF.
