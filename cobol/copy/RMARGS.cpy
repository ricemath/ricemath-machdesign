*> Working storage for the arguments of the calls (hand-written; the names are used by the generated files).
*> NAN is the double not-a-number (the bytes of the IEEE 754 value, little-endian).
01 NAN-BYTES PIC X(8) VALUE X"000000000000F87F".
01 NAN REDEFINES NAN-BYTES COMP-2.
*> A table of doubles for the arrays that a call reads, and one for the numbers that a call writes.
01 NT-AREA.
   05 NT COMP-2 OCCURS 256.
01 OUT-T-AREA.
   05 OUT-T COMP-2 OCCURS 256.
01 OUT-I-AREA.
   05 OUT-I BINARY-LONG OCCURS 16.
01 OUT-N BINARY-DOUBLE UNSIGNED.
01 OUT-U PIC X(256).
*> The settings block: the C library gives its size and alignment; 8192 bytes are enough.
01 SETTINGS-BLOCK PIC X(8192).
01 RC BINARY-LONG.
01 K-ONE BINARY-LONG VALUE 1.
01 K-FOUR BINARY-DOUBLE UNSIGNED VALUE 4.
01 K-ELEVEN BINARY-DOUBLE UNSIGNED VALUE 11.
01 K-NOSET PIC X(11) VALUE "no_such_set".
01 W-I BINARY-LONG.
01 K-NULLP POINTER VALUE NULL.
