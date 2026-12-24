      * Replays tests/fixtures/values.tsv through the COBOL entries and
      * checks that rejected input gives a status and the run goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEST-FIXTURES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIX ASSIGN TO "../../tests/fixtures/values.tsv"
               ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.
       DATA DIVISION.
       FILE SECTION.
       FD FIX.
       01 LINE-REC PIC X(60000).
       WORKING-STORAGE SECTION.
       COPY "RMSHT-STATUS.cpy".
       01 FS PIC XX.
       01 FN PIC X(40).
       01 ARGS-TXT PIC X(60000).
       01 ERR-TXT PIC X(100).
       01 VALS-TXT PIC X(60000).
       01 SCALE-TXT PIC X(60).
       01 TXT PIC X(60000).
       01 TOK PIC X(80).
       01 PTR BINARY-LONG.
       01 TXT-LEN BINARY-LONG.
       01 NA BINARY-LONG.
       01 NW BINARY-LONG.
       01 NUMS.
          05 A COMP-2 OCCURS 4000.
       01 WANTS.
          05 W COMP-2 OCCURS 8000.
       01 GOT.
          05 R COMP-2 OCCURS 8000.
       01 COEF.
          05 CX COMP-2 OCCURS 4000.
       01 SCRATCH.
          05 SC COMP-2 OCCURS 4000.
       01 SCALE COMP-2.
       01 DIFF COMP-2.
       01 XR COMP-2.
       01 XW COMP-2.
       01 TOLER COMP-2.
       01 I BINARY-LONG.
       01 J BINARY-LONG.
       01 N BINARY-C-LONG UNSIGNED.
       01 M BINARY-C-LONG UNSIGNED.
       01 K BINARY-C-LONG UNSIGNED.
       01 LEN-OUT BINARY-C-LONG UNSIGNED.
       01 SPIN BINARY-LONG.
       01 MI BINARY-LONG.
       01 RC BINARY-LONG.
       01 CHECKED BINARY-LONG VALUE 0.
       01 FAILED BINARY-LONG VALUE 0.
       01 EOF-FLAG PIC X VALUE "N".
       01 TAB PIC X VALUE X"09".
       PROCEDURE DIVISION.
       MAIN.
           OPEN INPUT FIX
           IF FS NOT = "00"
              DISPLAY "cannot open fixtures, status " FS
              MOVE 2 TO RETURN-CODE
              STOP RUN
           END-IF
           PERFORM UNTIL EOF-FLAG = "Y"
              READ FIX AT END MOVE "Y" TO EOF-FLAG
              NOT AT END PERFORM ONE-LINE
              END-READ
           END-PERFORM
           CLOSE FIX
           PERFORM REJECT-CASES
           DISPLAY "checked " CHECKED " failed " FAILED
           IF FAILED > 0 OR CHECKED = 0
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       ONE-LINE.
           IF LINE-REC(1:1) = "#" OR LINE-REC(1:8) = "function"
              EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO FN ARGS-TXT ERR-TXT VALS-TXT SCALE-TXT
           UNSTRING LINE-REC DELIMITED BY TAB INTO
              FN ARGS-TXT ERR-TXT VALS-TXT SCALE-TXT
           MOVE ARGS-TXT TO TXT
           PERFORM SPLIT
           MOVE TXT-LEN TO NA
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NA
              MOVE R(I) TO A(I)
           END-PERFORM
           MOVE VALS-TXT TO TXT
           PERFORM SPLIT
           MOVE TXT-LEN TO NW
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
              MOVE R(I) TO W(I)
           END-PERFORM
           COMPUTE SCALE = FUNCTION NUMVAL-F(SCALE-TXT)
           EVALUATE FUNCTION TRIM(FN)
              WHEN "gauss_legendre_rings" PERFORM C-GAUSS
              WHEN "equal_area_rings" PERFORM C-EQUAL-AREA
              WHEN "legendre_column" PERFORM C-LEG-COLUMN
              WHEN "legendre_value" PERFORM C-LEG-VALUE
              WHEN "wigner_d" PERFORM C-WIGNER
              WHEN "power_spectrum" PERFORM C-POWER
              WHEN "synthesis_at" PERFORM C-SYNTH-AT
              WHEN "spin_value" PERFORM C-SPIN-VALUE
              WHEN "polar" PERFORM C-POLAR
              WHEN "rotate" PERFORM C-ROTATE
              WHEN OTHER CONTINUE
           END-EVALUATE.

      * SPLIT: numbers of TXT (separated by ; or ,) go to R, count to TXT-LEN.
       SPLIT.
           MOVE 0 TO TXT-LEN
           MOVE 1 TO PTR
           PERFORM UNTIL PTR > 60000 OR TXT(PTR:) = SPACES
              MOVE SPACES TO TOK
              UNSTRING TXT DELIMITED BY ";" OR "," OR SPACE
                 INTO TOK WITH POINTER PTR
              IF TOK NOT = SPACES
                 ADD 1 TO TXT-LEN
                 COMPUTE R(TXT-LEN) = FUNCTION NUMVAL-F(TOK)
              END-IF
           END-PERFORM.

       COMPARE.
           ADD 1 TO CHECKED
           IF LEN-OUT NOT = NW
              ADD 1 TO FAILED
              DISPLAY "FAIL " FUNCTION TRIM(FN) ": length differs"
              EXIT PARAGRAPH
           END-IF
           IF RC NOT = RM-SHT-OK
              ADD 1 TO FAILED
              DISPLAY "FAIL " FUNCTION TRIM(FN) ": status " RC
              EXIT PARAGRAPH
           END-IF
           COMPUTE TOLER = 1.0E-10 * SCALE
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > NW
              MOVE R(J) TO XR
              MOVE W(J) TO XW
              IF XR = XW
                 MOVE 0 TO DIFF
              ELSE IF XR > XW
                 COMPUTE DIFF = XR - XW
              ELSE
                 COMPUTE DIFF = XW - XR
              END-IF END-IF
              IF DIFF > TOLER
                 ADD 1 TO FAILED
                 DISPLAY "FAIL " FUNCTION TRIM(FN) " "
                    FUNCTION TRIM(ARGS-TXT(1:60)) " index " J
                    " difference " DIFF
                 EXIT PERFORM
              END-IF
           END-PERFORM.

       C-GAUSS.
           COMPUTE N = A(1)
           COMPUTE LEN-OUT = 2 * N
           CALL "rmc_gauss_legendre_rings" USING
              BY REFERENCE R(1) BY VALUE N
              BY REFERENCE R(N + 1) BY VALUE N
              RETURNING RC
           PERFORM COMPARE.

       C-EQUAL-AREA.
           COMPUTE N = A(1)
           COMPUTE LEN-OUT = 3 * (4 * N - 1)
           CALL "rmc_equal_area_rings" USING
              BY VALUE N BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM COMPARE.

       C-LEG-COLUMN.
           COMPUTE M = A(1)
           COMPUTE LEN-OUT = A(2) - A(1) + 1
           CALL "rmc_legendre_column" USING
              BY VALUE M BY VALUE A(3)
              BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM COMPARE.

       C-LEG-VALUE.
           COMPUTE M = A(1)
           COMPUTE N = A(2)
           MOVE 1 TO LEN-OUT
           CALL "rmc_legendre_value" USING
              BY VALUE M BY VALUE N BY VALUE A(3)
              BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM COMPARE.

       C-WIGNER.
           COMPUTE N = A(1)
           COMPUTE LEN-OUT = (2 * N + 1) * (2 * N + 1)
           CALL "rmc_wigner_d" USING
              BY VALUE N BY VALUE A(2)
              BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM COMPARE.

       C-POWER.
           COMPUTE N = A(1)
           COMPUTE K = (N + 1) * (N + 2) / 2
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 * K
              MOVE A(I + 1) TO CX(I)
           END-PERFORM
           COMPUTE LEN-OUT = N + 1
           CALL "rmc_power_spectrum" USING
              BY REFERENCE CX(1) BY VALUE K BY VALUE N
              BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM COMPARE.

       C-SYNTH-AT.
           COMPUTE N = A(1)
           COMPUTE K = (N + 1) * (N + 2) / 2
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 * K
              MOVE A(3 + I) TO CX(I)
           END-PERFORM
           MOVE 1 TO LEN-OUT
           CALL "rmc_synthesis_at" USING
              BY REFERENCE CX(1) BY VALUE K BY VALUE N
              BY VALUE A(2) BY VALUE A(3)
              BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM COMPARE.

       C-SPIN-VALUE.
           COMPUTE SPIN = A(1)
           COMPUTE MI = A(2)
           COMPUTE N = A(3)
           MOVE 1 TO LEN-OUT
           CALL "rmc_spin_value" USING
              BY VALUE SPIN BY VALUE MI BY VALUE N BY VALUE A(4)
              BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM COMPARE.

       C-POLAR.
           MOVE 4 TO LEN-OUT
           MOVE 1 TO K
           CALL "rmc_polar" USING
              BY VALUE A(1) BY VALUE A(2)
              BY VALUE A(3) BY VALUE A(4) BY VALUE A(5)
              BY REFERENCE R(1) BY VALUE K
              RETURNING RC
           PERFORM COMPARE.

       C-ROTATE.
           COMPUTE N = A(1)
           COMPUTE K = (N + 1) * (N + 2) / 2
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 * K
              MOVE A(4 + I) TO CX(I)
           END-PERFORM
           COMPUTE LEN-OUT = 2 * K
           MOVE 4000 TO M
           CALL "rmc_rotate" USING
              BY REFERENCE CX(1) BY VALUE K BY VALUE N
              BY VALUE A(2) BY VALUE A(3) BY VALUE A(4)
              BY REFERENCE SC(1) BY VALUE M
              RETURNING RC
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 * K
              MOVE CX(I) TO R(I)
           END-PERFORM
           PERFORM COMPARE.

      * Input that the C library rejects: a status comes back, no stop.
       REJECT-CASES.
           MOVE 0 TO N
           CALL "rmc_equal_area_rings" USING
              BY VALUE N BY REFERENCE R(1) BY VALUE N
              RETURNING RC
           PERFORM EXPECT-BAD
           MOVE 5 TO N
           MOVE 2 TO LEN-OUT
           CALL "rmc_legendre_column" USING
              BY VALUE N BY VALUE 0.5E0
              BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM EXPECT-BAD
           MOVE 1 TO N
           MOVE 3 TO LEN-OUT
           CALL "rmc_wigner_d" USING
              BY VALUE N BY VALUE 0.5E0
              BY REFERENCE R(1) BY VALUE LEN-OUT
              RETURNING RC
           PERFORM EXPECT-BAD.

       EXPECT-BAD.
           ADD 1 TO CHECKED
           IF RC = RM-SHT-OK
              ADD 1 TO FAILED
              DISPLAY "FAIL rejected input gave status OK"
           END-IF.
