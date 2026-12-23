package com.ricemath.sht;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** An input value, alignment, grid kind or overlap is invalid. */
    INVALID,
    /** A buffer or a list has a wrong length. */
    LENGTH,
    /** A size or an address range overflows. */
    OVERFLOW,
    /** A buffer that is not empty has no storage. */
    NULL_BUFFER,
    /** The library failed inside. */
    INTERNAL;

    static ErrorKind fromStatus(int status) {
        return switch (status) {
            case 1 -> INVALID;
            case 2 -> LENGTH;
            case 3 -> OVERFLOW;
            case 4 -> NULL_BUFFER;
            default -> INTERNAL;
        };
    }
}
