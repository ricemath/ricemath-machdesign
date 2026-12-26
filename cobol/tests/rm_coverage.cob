IDENTIFICATION DIVISION.
PROGRAM-ID. RM-COVERAGE.
*> Coverage: each function of capi/include/ricemath_machdesign.h (read in place) must be called
*> with CALL "rm_machdesign_<name>" in the COBOL tests. The test fails when the header has no
*> function, and for each function that no COBOL test calls. No count is written here.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT SRC ASSIGN TO WS-PATH ORGANIZATION LINE SEQUENTIAL FILE STATUS IS WS-FS.
DATA DIVISION.
FILE SECTION.
FD SRC.
01 SRC-LINE PIC X(2000).
WORKING-STORAGE SECTION.
01 WS-PATH PIC X(80).
01 WS-FS PIC XX.
01 WS-FILES.
    05 FILLER PIC X(40) VALUE "cobol/generated/rm_invalid.cob".
    05 FILLER PIC X(40) VALUE "cobol/tests/rm_settings.cob".
    05 FILLER PIC X(40) VALUE "cobol/tests/rm_uncertain.cob".
    05 FILLER PIC X(40) VALUE "cobol/copy/RMSETPRC.cpy".
01 WS-FILE-TABLE REDEFINES WS-FILES.
    05 WS-FILE PIC X(40) OCCURS 4 TIMES.
01 WS-BUF PIC X(1500000).
01 WS-BUF-LEN USAGE BINARY-LONG VALUE 0.
01 WS-F USAGE BINARY-LONG.
01 WS-L USAGE BINARY-LONG.
01 WS-POS USAGE BINARY-LONG.
01 WS-END USAGE BINARY-LONG.
01 WS-NAME PIC X(100).
01 WS-PATTERN PIC X(120).
01 WS-PLEN USAGE BINARY-LONG.
01 WS-HITS USAGE BINARY-LONG.
01 WS-NAMES USAGE BINARY-LONG VALUE 0.
01 WS-MISSING USAGE BINARY-LONG VALUE 0.
PROCEDURE DIVISION.
MAIN-PARA.
    PERFORM VARYING WS-F FROM 1 BY 1 UNTIL WS-F > 4
        MOVE WS-FILE(WS-F) TO WS-PATH
        PERFORM LOAD-FILE
    END-PERFORM
    MOVE "capi/include/ricemath_machdesign.h" TO WS-PATH
    OPEN INPUT SRC
    IF WS-FS NOT = "00"
        DISPLAY "FAIL cannot open the header"
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL WS-FS NOT = "00"
        READ SRC
            AT END MOVE "10" TO WS-FS
            NOT AT END PERFORM ONE-HEADER-LINE
        END-READ
    END-PERFORM
    CLOSE SRC
    DISPLAY "rm_coverage: " WS-NAMES " header functions, " WS-MISSING " not called"
    IF WS-NAMES = 0
        DISPLAY "FAIL: no function found in the header"
        MOVE 1 TO RETURN-CODE
    END-IF
    IF WS-MISSING > 0 MOVE 1 TO RETURN-CODE END-IF
    STOP RUN.
LOAD-FILE.
    OPEN INPUT SRC
    IF WS-FS NOT = "00"
        DISPLAY "FAIL cannot open " FUNCTION TRIM(WS-PATH)
        ADD 1 TO WS-MISSING
        EXIT PARAGRAPH
    END-IF
    PERFORM UNTIL WS-FS NOT = "00"
        READ SRC
            AT END MOVE "10" TO WS-FS
            NOT AT END
                IF SRC-LINE NOT = SPACES
                    MOVE FUNCTION LENGTH(FUNCTION TRIM(SRC-LINE TRAILING)) TO WS-L
                    IF WS-BUF-LEN + WS-L + 1 < 1500000
                        MOVE SRC-LINE(1:WS-L) TO WS-BUF(WS-BUF-LEN + 1:WS-L)
                        ADD WS-L TO WS-BUF-LEN
                        ADD 1 TO WS-BUF-LEN
                    END-IF
                END-IF
        END-READ
    END-PERFORM
    CLOSE SRC.
ONE-HEADER-LINE.
    IF SRC-LINE(1:21) = "int32_t rm_machdesign" OR SRC-LINE(1:20) = "size_t rm_machdesign"
        MOVE 0 TO WS-POS
        INSPECT SRC-LINE TALLYING WS-POS FOR CHARACTERS BEFORE INITIAL "rm_machdesign_"
        ADD 1 TO WS-POS
        MOVE 0 TO WS-END
        INSPECT SRC-LINE TALLYING WS-END FOR CHARACTERS BEFORE INITIAL "("
        COMPUTE WS-L = WS-END - WS-POS + 1
        MOVE SPACES TO WS-PATTERN
        MOVE '"' TO WS-PATTERN(1:1)
        MOVE SRC-LINE(WS-POS:WS-L) TO WS-PATTERN(2:WS-L)
        MOVE '"' TO WS-PATTERN(WS-L + 2:1)
        COMPUTE WS-PLEN = WS-L + 2
        MOVE 0 TO WS-HITS
        INSPECT WS-BUF(1:WS-BUF-LEN) TALLYING WS-HITS FOR ALL WS-PATTERN(1:WS-PLEN)
        ADD 1 TO WS-NAMES
        IF WS-HITS = 0
            DISPLAY "FAIL not called in a COBOL test: " WS-PATTERN(2:WS-L)
            ADD 1 TO WS-MISSING
        END-IF
    END-IF.
