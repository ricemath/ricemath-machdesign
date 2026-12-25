*> Settings helpers (PROCEDURE DIVISION paragraphs). The parsing is the one of the C library;
*> these paragraphs only read a file or the environment and call the C functions.
*>   RS-DEFAULTS    RS-BLOCK = the library defaults (RS-RC is the status)
*>   RS-FROM-FILE   apply the file RS-FILE-NAME: a name that ends in .env is an env text, else YAML
*>   RS-FROM-ENV    apply the variables RICEMATH_MACHDESIGN_* of the environment
*>   RS-SET-DEFAULT keep RS-BLOCK as the default block;  RS-USE-DEFAULT copy it back
*>   RS-WRITE-YAML  RS-YAML = the settings as YAML text, RS-NEEDED = its length
*>   RS-DESCRIBE    display key, unit, citation and text of each setting
RS-DEFAULTS.
    CALL "rm_machdesign_settings_default" USING
        BY REFERENCE RS-BLOCK RM-DETAIL RETURNING RS-RC
    END-CALL.
RS-FROM-FILE.
    MOVE SPACES TO RS-TEXT
    MOVE 0 TO RS-TEXT-LEN
    OPEN INPUT RS-FILE
    IF RS-FS NOT = "00"
        MOVE RM-MACHDESIGN-BAD-ARGUMENT TO RS-RC
        EXIT PARAGRAPH
    END-IF
    PERFORM UNTIL RS-FS NOT = "00"
        READ RS-FILE
            AT END MOVE "10" TO RS-FS
            NOT AT END
                MOVE FUNCTION LENGTH(FUNCTION TRIM(RS-FILE-LINE TRAILING)) TO RS-I
                IF RS-FILE-LINE = SPACES MOVE 0 TO RS-I END-IF
                IF RS-I > 0
                    MOVE RS-FILE-LINE(1:RS-I) TO RS-TEXT(RS-TEXT-LEN + 1:RS-I)
                    ADD RS-I TO RS-TEXT-LEN
                END-IF
                ADD 1 TO RS-TEXT-LEN
                MOVE RS-LF TO RS-TEXT(RS-TEXT-LEN:1)
        END-READ
    END-PERFORM
    CLOSE RS-FILE
    MOVE FUNCTION LENGTH(FUNCTION TRIM(RS-FILE-NAME TRAILING)) TO RS-I
    IF RS-I > 4 AND RS-FILE-NAME(RS-I - 3:4) = ".env"
        CALL "rm_machdesign_settings_apply_env_text" USING
            BY REFERENCE RS-BLOCK RS-TEXT BY VALUE RS-TEXT-LEN
            BY REFERENCE RS-APPLIED RM-DETAIL RETURNING RS-RC
        END-CALL
    ELSE
        CALL "rm_machdesign_settings_apply_yaml" USING
            BY REFERENCE RS-BLOCK RS-TEXT BY VALUE RS-TEXT-LEN
            BY REFERENCE RS-APPLIED RM-DETAIL RETURNING RS-RC
        END-CALL
    END-IF.
RS-FROM-ENV.
    MOVE 0 TO RS-RC
    CALL "rm_machdesign_settings_info_count" RETURNING RS-COUNT END-CALL
    PERFORM VARYING RS-INDEX FROM 0 BY 1 UNTIL RS-INDEX >= RS-COUNT OR RS-RC NOT = 0
        CALL "rm_machdesign_settings_info" USING
            BY VALUE RS-INDEX BY REFERENCE RM-SETTING-INFO RM-DETAIL RETURNING RS-RC
        END-CALL
        IF RS-RC = 0
            SET ADDRESS OF RS-VIEW TO RM-SETTING-INFO-KEY
            MOVE SPACES TO RS-KEY
            MOVE RS-VIEW(1:RM-SETTING-INFO-KEY-LEN) TO RS-KEY
            MOVE RM-SETTING-INFO-KEY-LEN TO RS-KEY-LEN
            MOVE SPACES TO RS-NAME
            MOVE "RICEMATH_MACHDESIGN_" TO RS-NAME
            MOVE 20 TO RS-NAME-LEN
            PERFORM VARYING RS-I FROM 1 BY 1 UNTIL RS-I > RS-KEY-LEN
                IF RS-KEY(RS-I:1) = "."
                    MOVE "__" TO RS-NAME(RS-NAME-LEN + 1:2)
                    ADD 2 TO RS-NAME-LEN
                ELSE
                    MOVE FUNCTION UPPER-CASE(RS-KEY(RS-I:1)) TO RS-NAME(RS-NAME-LEN + 1:1)
                    ADD 1 TO RS-NAME-LEN
                END-IF
            END-PERFORM
            PERFORM RS-ONE-VARIABLE
            *> The standard deviation has the same name with _SD.
            MOVE "_SD" TO RS-NAME(RS-NAME-LEN + 1:3)
            ADD 3 TO RS-NAME-LEN
            PERFORM RS-ONE-VARIABLE
        END-IF
    END-PERFORM.
RS-ONE-VARIABLE.
    MOVE SPACES TO RS-VALUE
    DISPLAY RS-NAME(1:RS-NAME-LEN) UPON ENVIRONMENT-NAME
    ACCEPT RS-VALUE FROM ENVIRONMENT-VALUE
        ON EXCEPTION MOVE SPACES TO RS-VALUE
    END-ACCEPT
    IF RS-VALUE NOT = SPACES
        MOVE FUNCTION LENGTH(FUNCTION TRIM(RS-VALUE TRAILING)) TO RS-VALUE-LEN
        CALL "rm_machdesign_settings_apply_env_var" USING
            BY REFERENCE RS-BLOCK RS-NAME BY VALUE RS-NAME-LEN
            BY REFERENCE RS-VALUE BY VALUE RS-VALUE-LEN
            BY REFERENCE RS-USED RM-DETAIL RETURNING RS-RC
        END-CALL
    END-IF.
RS-SET-DEFAULT.
    MOVE RS-BLOCK TO RS-DEFAULT-BLOCK.
RS-USE-DEFAULT.
    MOVE RS-DEFAULT-BLOCK TO RS-BLOCK.
RS-WRITE-YAML.
    MOVE SPACES TO RS-YAML
    CALL "rm_machdesign_settings_yaml" USING
        BY REFERENCE RS-BLOCK RS-YAML BY VALUE 65536
        BY REFERENCE RS-NEEDED RM-DETAIL RETURNING RS-RC
    END-CALL.
RS-DESCRIBE.
    CALL "rm_machdesign_settings_info_count" RETURNING RS-COUNT END-CALL
    PERFORM VARYING RS-INDEX FROM 0 BY 1 UNTIL RS-INDEX >= RS-COUNT
        CALL "rm_machdesign_settings_info" USING
            BY VALUE RS-INDEX BY REFERENCE RM-SETTING-INFO RM-DETAIL RETURNING RS-RC
        END-CALL
        SET ADDRESS OF RS-VIEW TO RM-SETTING-INFO-KEY
        DISPLAY RS-VIEW(1:RM-SETTING-INFO-KEY-LEN) " [" WITH NO ADVANCING
        SET ADDRESS OF RS-VIEW TO RM-SETTING-INFO-UNIT
        DISPLAY RS-VIEW(1:RM-SETTING-INFO-UNIT-LEN) "] " WITH NO ADVANCING
        SET ADDRESS OF RS-VIEW TO RM-SETTING-INFO-CITATION
        DISPLAY RS-VIEW(1:RM-SETTING-INFO-CITATION-LEN)
    END-PERFORM.
