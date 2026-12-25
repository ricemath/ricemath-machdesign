package com.ricemath.machdesign;

/** An error of a call: the kind, the name of the argument (or null) and the reason (or null). */
public final class MachdesignException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final transient String kind;
    private final transient String argument;
    private final transient String reason;
    private final int code;
    private final int line;
    private final int start;
    private final int end;

    /**
     * Make an error.
     *
     * @param code the status code of the C library
     * @param kind the name of the kind, for example {@code OutOfRange}
     * @param argument the name of the argument, or null
     * @param reason the reason, or null
     * @param line the line of a config text error (0 when none)
     * @param start the first byte of the fault of a config text error
     * @param end the byte after the fault of a config text error
     */
    public MachdesignException(int code, String kind, String argument, String reason, int line, int start, int end) {
        super(kind + (argument == null ? "" : ": " + argument) + (reason == null ? "" : ": " + reason));
        this.code = code;
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
        this.line = line;
        this.start = start;
        this.end = end;
    }

    /** @return the name of the kind, for example {@code NotFinite} or {@code ConfigUnknownKey} */
    public String kind() {
        return kind;
    }

    /** @return the name of the argument, or null */
    public String argument() {
        return argument;
    }

    /** @return the reason, or null */
    public String reason() {
        return reason;
    }

    /** @return the status code of the C library */
    public int code() {
        return code;
    }

    /** @return the line of a config text error (1-based), or 0 */
    public int line() {
        return line;
    }

    /** @return the first byte of the fault of a config text error */
    public int start() {
        return start;
    }

    /** @return the byte after the fault of a config text error */
    public int end() {
        return end;
    }
}
