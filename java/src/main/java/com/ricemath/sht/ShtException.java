package com.ricemath.sht;

/** The error of a call. It has the error kind, the argument name and the reason of the C library. */
public final class ShtException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The name of the argument that caused the error. */
    private final String argument;
    /** The reason text of the library. */
    private final String reason;

    /**
     * Make an error.
     *
     * @param kind the error kind
     * @param argument the name of the argument
     * @param reason the reason text
     */
    public ShtException(ErrorKind kind, String argument, String reason) {
        super(kind + ": " + argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /**
     * Return the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Return the name of the argument that caused the error.
     *
     * @return the argument name
     */
    public String argument() {
        return argument;
    }

    /**
     * Return the reason text.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }
}
