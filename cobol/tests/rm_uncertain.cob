IDENTIFICATION DIVISION.
PROGRAM-ID. RM-UNCERTAIN-TEST.
*> Uncertain numbers (spec/uncertainty.md): the _u form, the _propagate form with and without
*> a correlation matrix, an exact input, a bad standard deviation and a bad correlation.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
COPY RMTYPES.
01 WS-RC USAGE BINARY-LONG.
01 WS-FAILS USAGE BINARY-LONG VALUE 0.
01 WS-WANT USAGE COMP-2.
01 WS-GOT USAGE COMP-2.
01 WS-PLAIN USAGE COMP-2.
01 WS-STD-U USAGE COMP-2.
01 WS-K USAGE COMP-2 VALUE 0.2.
01 WS-D USAGE COMP-2 VALUE 0.01.
01 WS-F USAGE COMP-2 VALUE 1000.0.
01 WS-NULLPTR USAGE POINTER VALUE NULL.
COPY RMINPUT.
PROCEDURE DIVISION.
MAIN-PARA.
    *> bolt_torque(k, d, force) = k d force: 0.2 +/- 0.02, 0.01, 1000 gives 2 +/- 0.2.
    PERFORM SET-INPUTS
    CALL "rm_machdesign_bolt_torque_u" USING
        BY REFERENCE U-MEAS RM-UNCERTAIN RM-DETAIL RETURNING WS-RC
    END-CALL
    MOVE 2.0 TO WS-WANT
    MOVE RM-UNCERTAIN-VALUE TO WS-GOT
    PERFORM CHECK-STATUS-AND-VALUE
    MOVE RM-UNCERTAIN-STD-DEV TO WS-STD-U
    MOVE 0.2 TO WS-WANT
    MOVE RM-UNCERTAIN-STD-DEV TO WS-GOT
    PERFORM CHECK-NEAR
    IF RM-UNCERTAIN-WARNING-KIND NOT = RM-MACHDESIGN-WARNING-NONE
        DISPLAY "FAIL: warning on a plain case"
        ADD 1 TO WS-FAILS
    END-IF
    *> The plain call gives the same value.
    CALL "rm_machdesign_bolt_torque" USING
        BY VALUE WS-K WS-D WS-F BY REFERENCE WS-PLAIN RM-DETAIL RETURNING WS-RC
    END-CALL
    IF WS-PLAIN NOT = RM-UNCERTAIN-VALUE
        DISPLAY "FAIL: value of _u differs from the plain call"
        ADD 1 TO WS-FAILS
    END-IF
    *> Exact inputs (standard deviation 0) give standard deviation 0.
    MOVE 0.0 TO U-STD(1)
    CALL "rm_machdesign_bolt_torque_u" USING
        BY REFERENCE U-MEAS RM-UNCERTAIN RM-DETAIL RETURNING WS-RC
    END-CALL
    IF WS-RC NOT = 0 OR RM-UNCERTAIN-STD-DEV NOT = 0
        DISPLAY "FAIL: exact inputs"
        ADD 1 TO WS-FAILS
    END-IF
    *> propagate without a correlation matrix (independent inputs) equals _u.
    PERFORM SET-INPUTS
    CALL "rm_machdesign_bolt_torque_propagate" USING
        BY REFERENCE U-VALUES U-STDS BY VALUE WS-NULLPTR
        BY REFERENCE RM-UNCERTAIN U-GRAD RM-DETAIL RETURNING WS-RC
    END-CALL
    IF WS-RC NOT = 0 OR RM-UNCERTAIN-STD-DEV NOT = WS-STD-U
        DISPLAY "FAIL: propagate without correlation"
        ADD 1 TO WS-FAILS
    END-IF
    *> The gradient: d/dk = d force = 10.
    MOVE 10.0 TO WS-WANT
    MOVE U-GRAD-V(1) TO WS-GOT
    PERFORM CHECK-NEAR
    *> Full correlation of k and d makes the standard deviation larger.
    MOVE 0.001 TO U-STDS-V(2)
    MOVE 1.0 TO U-CORR(2)
    MOVE 1.0 TO U-CORR(4)
    CALL "rm_machdesign_bolt_torque_propagate" USING
        BY REFERENCE U-VALUES U-STDS U-CORR-ALL
        RM-UNCERTAIN U-GRAD RM-DETAIL RETURNING WS-RC
    END-CALL
    IF WS-RC NOT = 0 OR RM-UNCERTAIN-STD-DEV NOT > WS-STD-U
        DISPLAY "FAIL: correlated standard deviation " RM-UNCERTAIN-STD-DEV
        ADD 1 TO WS-FAILS
    END-IF
    *> A negative standard deviation is an error with kind BAD-STD-DEV.
    PERFORM SET-INPUTS
    MOVE -1.0 TO U-STD(1)
    CALL "rm_machdesign_bolt_torque_u" USING
        BY REFERENCE U-MEAS RM-UNCERTAIN RM-DETAIL RETURNING WS-RC
    END-CALL
    IF WS-RC NOT = RM-MACHDESIGN-BAD-STD-DEV OR RM-DETAIL-KIND NOT = WS-RC
        DISPLAY "FAIL: negative standard deviation, status " WS-RC
        ADD 1 TO WS-FAILS
    END-IF
    *> A correlation matrix with a diagonal other than 1 is an error.
    PERFORM SET-INPUTS
    MOVE 2.0 TO U-CORR(1)
    CALL "rm_machdesign_bolt_torque_propagate" USING
        BY REFERENCE U-VALUES U-STDS U-CORR-ALL
        RM-UNCERTAIN U-GRAD RM-DETAIL RETURNING WS-RC
    END-CALL
    IF WS-RC NOT = RM-MACHDESIGN-BAD-CORRELATION
        DISPLAY "FAIL: bad correlation, status " WS-RC
        ADD 1 TO WS-FAILS
    END-IF
    DISPLAY "rm_uncertain: " WS-FAILS " failures"
    IF WS-FAILS > 0 MOVE 1 TO RETURN-CODE END-IF
    STOP RUN.
SET-INPUTS.
    MOVE 0.2 TO U-VAL(1) U-VALUES-V(1)
    MOVE 0.02 TO U-STD(1) U-STDS-V(1)
    MOVE 0.01 TO U-VAL(2) U-VALUES-V(2)
    MOVE 0.0 TO U-STD(2) U-STDS-V(2)
    MOVE 1000.0 TO U-VAL(3) U-VALUES-V(3)
    MOVE 0.0 TO U-STD(3) U-STDS-V(3)
    INITIALIZE U-CORR-ALL
    MOVE 1.0 TO U-CORR(1) U-CORR(5) U-CORR(9).
CHECK-STATUS-AND-VALUE.
    IF WS-RC NOT = 0
        DISPLAY "FAIL: status " WS-RC
        ADD 1 TO WS-FAILS
    END-IF
    PERFORM CHECK-NEAR.
CHECK-NEAR.
    IF FUNCTION ABS(WS-GOT - WS-WANT) > 1.0E-9 * FUNCTION ABS(WS-WANT)
        DISPLAY "FAIL: got " WS-GOT " want " WS-WANT
        ADD 1 TO WS-FAILS
    END-IF.
