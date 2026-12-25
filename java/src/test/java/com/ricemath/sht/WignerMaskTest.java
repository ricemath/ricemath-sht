package com.ricemath.sht;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays the Wigner and mask reference files with the Rust tolerances and checks one invalid input. */
public final class WignerMaskTest {
    private WignerMaskTest() {
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static List<String[]> rows(String file, String name) throws IOException {
        List<String[]> found = new ArrayList<>();
        for (String line : Files.readAllLines(Path.of(file))) {
            String[] c = line.split("\t");
            if (!line.startsWith("#") && c[0].equals(name)) {
                found.add(c);
            }
        }
        check(!found.isEmpty(), "no rows for " + name);
        return found;
    }

    private static int[] ints(String text) {
        String[] p = text.split(";");
        int[] a = new int[p.length];
        for (int i = 0; i < p.length; i++) {
            a[i] = Integer.parseInt(p[i]);
        }
        return a;
    }

    private static double[] numbers(String text) {
        String[] p = text.split(",");
        double[] a = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            a[i] = Double.parseDouble(p[i]);
        }
        return a;
    }

    private static void near(double got, double want, double tolerance, String what) {
        check(Math.abs(got - want) <= tolerance, what + ": " + got + " vs " + want);
    }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws IOException when a reference file cannot be read
     */
    public static void main(String[] args) throws IOException {
        String w = "tests/fixtures/wigner.tsv";
        String m = "tests/fixtures/masked.tsv";
        for (String[] r : rows(w, "w3j_big")) {
            int[] a = ints(r[1]);
            near(Sht.wigner3j(a[0], a[1], a[2], a[3], a[4], a[5]), Double.parseDouble(r[3]), 1e-14, "w3j");
        }
        for (String[] r : rows(w, "cg")) {
            int[] a = ints(r[1]);
            near(Sht.clebschGordan(a[0], a[1], a[2], a[3], a[4], a[5]), Double.parseDouble(r[3]), 1e-14, "cg");
            near(Sht.clebschGordanF32(a[0], a[1], a[2], a[3], a[4], a[5]), Double.parseDouble(r[3]), 1e-5, "cg32");
        }
        for (String[] r : rows(w, "gaunt")) {
            int[] a = ints(r[1]);
            near(Sht.gaunt(a[0], a[1], a[2], a[3], a[4], a[5]), Double.parseDouble(r[3]), 1e-14, "gaunt");
        }
        for (String[] r : rows(w, "w3j_all")) {
            int[] a = ints(r[1]);
            Sht.Wigner3jFamily f = Sht.wigner3jAll(a[0], a[1], a[2], a[3]);
            double[] want = numbers(r[3]);
            check(f.values().length == want.length, "family length");
            check(f.first() == Sht.wigner3jRange(a[0], a[1], a[2], a[3])[0], "family first");
            for (int i = 0; i < want.length; i++) {
                near(f.values()[i], want[i], 1e-14, "family");
            }
        }
        for (String[] r : rows(m, "mask_m")) {
            String[] a = r[1].split(";");
            double[] got = Sht.maskCoupling(numbers(a[1]), Integer.parseInt(a[0]));
            double[] want = numbers(r[3]);
            for (int i = 0; i < want.length; i++) {
                near(got[i], want[i], 1e-12, "mask_m");
            }
        }
        for (String[] r : rows(m, "mask_solve")) {
            String[] a = r[1].split(";");
            double[] got = Sht.decouple(numbers(a[1]), Integer.parseInt(a[0]), numbers(a[2]));
            double[] want = numbers(r[3]);
            for (int i = 0; i < want.length; i++) {
                near(got[i], want[i], 1e-13, "mask_solve");
            }
        }
        try {
            Sht.gaunt(2000, 1, 1, 0, 0, 0);
            throw new AssertionError("expected an ShtException");
        } catch (ShtException e) {
            check(e.argument().equals("l1"), "argument " + e.argument());
        }
        Sht.Wind wind = Sht.vectorSynthesis(new double[6], new double[6], 1, 1.0, 1);
        check(wind.north().length == 12 && wind.east().length == 12, "vector size");
        System.out.println("WignerMaskTest ok");
    }
}
