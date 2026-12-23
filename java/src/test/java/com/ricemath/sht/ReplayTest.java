package com.ricemath.sht;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.atomic.AtomicInteger;

/** Replays tests/fixtures/values.tsv through the Java methods, then checks f32 and four threads. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double[] numbers(String text) {
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = Double.parseDouble(parts[i]);
        }
        return out;
    }

    private static double[] join(double[]... parts) {
        int n = 0;
        for (double[] p : parts) {
            n += p.length;
        }
        double[] out = new double[n];
        int at = 0;
        for (double[] p : parts) {
            System.arraycopy(p, 0, out, at, p.length);
            at += p.length;
        }
        return out;
    }

    private static Grid.Family family(String name) {
        return Grid.Family.valueOf(name.toUpperCase(Locale.ROOT));
    }

    /** Evaluate one fixture row with the f64 methods. */
    private static double[] evaluate(String name, String[] a) {
        switch (name) {
            case "gauss_legendre_rings": {
                Sht.Rings r = Sht.gaussLegendreRings(Integer.parseInt(a[0]));
                return join(r.cosines(), r.weights());
            }
            case "legendre_column":
                return Sht.legendreColumn(Integer.parseInt(a[0]), Double.parseDouble(a[2]),
                    Integer.parseInt(a[1]) - Integer.parseInt(a[0]) + 1);
            case "legendre_value":
                return new double[] {Sht.legendreValue(Integer.parseInt(a[0]), Integer.parseInt(a[1]),
                    Double.parseDouble(a[2]))};
            case "ring_weights":
                return Sht.ringWeights(new Grid(family(a[0]), Integer.parseInt(a[1]), 0)).weights();
            case "synthesis_at":
                return new double[] {Sht.synthesisAt(numbers(a[3]), Integer.parseInt(a[0]),
                    Double.parseDouble(a[1]), Double.parseDouble(a[2]))};
            case "wigner_d":
                return Sht.wignerD(Integer.parseInt(a[0]), Double.parseDouble(a[1]));
            case "rotate":
                return Sht.rotate(numbers(a[4]), Integer.parseInt(a[0]), Double.parseDouble(a[1]),
                    Double.parseDouble(a[2]), Double.parseDouble(a[3]));
            case "power_spectrum":
                return Sht.powerSpectrum(numbers(a[1]), Integer.parseInt(a[0]));
            case "spin_value":
                return new double[] {Sht.spinValue(Integer.parseInt(a[0]), Integer.parseInt(a[1]),
                    Integer.parseInt(a[2]), Double.parseDouble(a[3]))};
            case "equal_area_rings":
                return Sht.equalAreaRings(Integer.parseInt(a[0]));
            case "polar": {
                Sht.PolarResult p = Sht.polar(Double.parseDouble(a[0]), Double.parseDouble(a[1]),
                    new double[] {Double.parseDouble(a[2]), Double.parseDouble(a[3]), Double.parseDouble(a[4])});
                return new double[] {p.amplitude(), p.amplitudeStdDev(), p.phase(), p.phaseStdDev()};
            }
            default:
                throw new AssertionError("unknown fixture function " + name);
        }
    }

    private static int replayAll(List<String[]> rows) {
        int count = 0;
        for (String[] row : rows) {
            double[] got = evaluate(row[0], row[1].split(";", -1));
            double[] want = numbers(row[3]);
            check(got.length == want.length, row[0] + " length");
            double tolerance = row[0].startsWith("legendre_") ? 32768 * Math.ulp(1.0) : 1e-12;
            double scale = row[4].isEmpty() ? 1.0 : Double.parseDouble(row[4]);
            for (int i = 0; i < got.length; i++) {
                check(Math.abs(got[i] - want[i]) <= tolerance * Math.max(1.0, scale),
                    row[0] + " " + row[1] + " item " + i + ": " + got[i] + " vs " + want[i]);
            }
            count++;
        }
        return count;
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        List<String[]> rows = new ArrayList<>();
        try {
            for (String line : Files.readAllLines(Path.of("tests/fixtures/values.tsv"))) {
                if (!line.startsWith("#") && !line.startsWith("function\t")) {
                    String[] f = line.split("\t", -1);
                    check(f.length == 5 && f[2].isEmpty(), "fixture row " + line);
                    rows.add(f);
                }
            }
        } catch (IOException e) {
            throw new AssertionError("run this test from the repository root", e);
        }
        int n = replayAll(rows);
        check(n > 100, "fixture rows replayed");

        // f32 forms agree with the f64 forms to single precision.
        float[] w32 = Sht.gaussLegendreRingsF32(3).weights();
        double[] w64 = Sht.gaussLegendreRings(3).weights();
        for (int i = 0; i < 3; i++) {
            check(Math.abs(w32[i] - w64[i]) < 1e-6, "f32 rings");
        }
        check(Math.abs(Sht.legendreValue(0, 2, 0.5f) - Sht.legendreValue(0, 2, 0.5)) < 1e-6, "f32 legendre");
        // Zero deviations give zero uncertainty, and the values equal the plain call.
        double[] coef = {1.0, 0.0, 0.5, 0.0, 0.25, 0.125};
        Grid grid = new Grid(Grid.Family.GAUSS_LEGENDRE, 2, 5);
        double[] plain = Sht.synthesis(coef, 1, grid);
        Sht.Uncertain u = Sht.synthesisU(coef, new double[] {0.0}, 1, grid);
        for (int i = 0; i < plain.length; i++) {
            check(plain[i] == u.value()[i] && u.uncertainty()[i] == 0.0, "synthesis_u zero deviation");
        }
        // Round trip through analysis.
        double[] back = Sht.analysis(plain, grid, 1);
        for (int i = 0; i < coef.length; i++) {
            check(Math.abs(back[i] - coef[i]) < 1e-12, "analysis round trip " + i);
        }

        // Four threads replay the fixtures at once.
        AtomicInteger total = new AtomicInteger();
        CyclicBarrier barrier = new CyclicBarrier(4);
        List<Thread> threads = new ArrayList<>();
        List<Throwable> failures = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread thread = new Thread(() -> {
                try {
                    barrier.await();
                    total.addAndGet(replayAll(rows));
                } catch (Throwable e) {
                    synchronized (failures) {
                        failures.add(e);
                    }
                }
            });
            threads.add(thread);
            thread.start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        check(failures.isEmpty(), "threads failed: " + failures);
        check(total.get() == 4 * n, "four threads each replayed every row");
        System.out.println("ReplayTest ok: " + n + " rows, 4 threads");
    }
}
