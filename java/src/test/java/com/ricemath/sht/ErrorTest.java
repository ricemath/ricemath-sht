package com.ricemath.sht;

/** Checks that rejected input gives a Java exception with the error kind and its fields. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static ShtException rejected(Runnable call) {
        try {
            call.run();
        } catch (ShtException e) {
            return e;
        }
        throw new AssertionError("expected an ShtException");
    }

    /**
     * Run the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Grid grid = new Grid(Grid.Family.GAUSS_LEGENDRE, 2, 5);
        // A coefficient list of the wrong length: the C library reports a length error.
        ShtException e = rejected(() -> Sht.synthesis(new double[2], 1, grid));
        check(e.kind() == ErrorKind.LENGTH, "kind " + e.kind());
        check(e.argument().equals("coefficients"), "argument " + e.argument());
        check(!e.reason().isEmpty(), "reason");
        // The same through the f32 form.
        e = rejected(() -> Sht.synthesis(new float[2], 1, grid));
        check(e.kind() == ErrorKind.LENGTH, "f32 kind");
        // A value zero within its uncertainty has no phase.
        e = rejected(() -> Sht.polar(0.01, 0.0, new double[] {0.01, 0.01, 0.0}));
        check(e.kind() == ErrorKind.INVALID, "polar kind " + e.kind());
        // A bad std_dev names std_dev.
        e = rejected(() -> Sht.powerSpectrumU(new double[] {1.0, 0.0}, new double[] {-1.0}, 0));
        check(e.argument().equals("std_dev"), "std_dev argument " + e.argument());
        // A bound of the Java layer.
        e = rejected(() -> Sht.wignerD(2000, 0.5));
        check(e.kind() == ErrorKind.INVALID && e.argument().equals("l"), "wigner bound");
        e = rejected(() -> Sht.polar(1.0, 1.0, new double[2]));
        check(e.kind() == ErrorKind.LENGTH && e.argument().equals("variance"), "variance length");
        // The process still works after the errors.
        check(Sht.legendreValue(0, 0, 0.5) > 0.0, "call after error");
        System.out.println("ErrorTest ok");
    }
}
