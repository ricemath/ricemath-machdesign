*> Input tables of an uncertain call with 3 inputs (up to 8). Copy in WORKING-STORAGE SECTION.
*>   U-MEAS    measured numbers for a _u call: U-VAL(i) and U-STD(i) (value and standard deviation)
*>   U-VALUES, U-STDS, U-CORR   arrays for a _propagate call (U-CORR is a row-major matrix, 8 x 8 at most)
*>   U-GRAD    gradient result of a _propagate call
01 U-MEAS.
    05 U-MEAS-ITEM OCCURS 8 TIMES.
        10 U-VAL USAGE COMP-2.
        10 U-STD USAGE COMP-2.
01 U-VALUES.
    05 U-VALUES-V USAGE COMP-2 OCCURS 8 TIMES.
01 U-STDS.
    05 U-STDS-V USAGE COMP-2 OCCURS 8 TIMES.
01 U-CORR-ALL.
    05 U-CORR USAGE COMP-2 OCCURS 64 TIMES.
01 U-GRAD.
    05 U-GRAD-V USAGE COMP-2 OCCURS 8 TIMES.
