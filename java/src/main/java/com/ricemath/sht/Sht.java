package com.ricemath.sht;

/**
 * Spherical harmonic transforms with sample uncertainties.
 * Angles are in radians. Complex values are interleaved real and imaginary numbers.
 * Coefficients use order first, then degree. Each method calls the C library.
 * Methods keep no memory after the call and are safe to call from many threads.
 */
public final class Sht {
    /** Largest degree of scalar transforms. */
    public static final int MAX_DEGREE = 16384;
    private static final int MAX_SPIN = 4096;
    private static final int MAX_ROTATE = 1024;
    private static final int MAX_RINGS = 65535;
    private static final long MAX_ITEMS = 1L << 28;

    private Sht() {
    }

    private static void bounded(long value, String name, long max) {
        if (value < 0 || value > max) {
            throw new ShtException(ErrorKind.INVALID, name, "out of range");
        }
    }

    private static int items(long value, String name) {
        if (value > MAX_ITEMS) {
            throw new ShtException(ErrorKind.OVERFLOW, name, "too large");
        }
        return (int) value;
    }

    private static int mapLength(Grid grid) {
        bounded(grid.count(), "count", MAX_RINGS);
        bounded(grid.longitudes(), "longitudes", MAX_RINGS);
        return items((long) grid.count() * grid.longitudes(), "map");
    }

    private static int triangle(int top) {
        bounded(top, "top", MAX_DEGREE);
        return items((long) (top + 1) * (top + 2) / 2, "coefficients");
    }

    private static int square(int top) {
        bounded(top, "top", MAX_SPIN);
        return (top + 1) * (top + 1);
    }

    private static int pixels(int nSide) {
        bounded(nSide, "n_side", MAX_SPIN);
        return 12 * nSide * nSide;
    }

    /**
     * Return ring cosines and quadrature weights of Gauss-Legendre rings. The weights integrate over the cosine.
     *
     * @param count the number of items or rings
     * @return the cosines and the weights
     * @throws ShtException when the library rejects an input
     */
    public static Rings gaussLegendreRings(int count) {
        bounded(count, "count", MAX_RINGS);
        double[] c = new double[count];
        double[] w = new double[count];
        Native.call("gauss_legendre_rings", Native.out(c, 1), Native.out(w, 1));
        return new Rings(c, w);
    }

    /**
     * Return normalized associated Legendre values for the degrees m through m + count - 1.
     *
     * @param m the order
     * @param cosine the cosine of the colatitude, dimensionless
     * @param count the number of items or rings
     * @return the dimensionless values
     * @throws ShtException when the library rejects an input
     */
    public static double[] legendreColumn(int m, double cosine, int count) {
        bounded(m, "m", MAX_DEGREE);
        bounded(count, "count", MAX_DEGREE + 1L);
        double[] o = new double[count];
        Native.call("legendre_column", (long) m, cosine, Native.out(o, 1));
        return o;
    }

    /**
     * Return the normalized associated Legendre value of one degree.
     *
     * @param m the order
     * @param degree the degree
     * @param x the cosine argument, dimensionless
     * @return the dimensionless value
     * @throws ShtException when the library rejects an input
     */
    public static double legendreValue(int m, int degree, double x) {
        bounded(m, "m", MAX_DEGREE);
        bounded(degree, "degree", MAX_DEGREE);
        double[] o = new double[1];
        Native.call("legendre_value", (long) m, (long) degree, x, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return ring cosines and quadrature weights of the selected ring family.
     *
     * @param rings the grid; its longitudes field is ignored
     * @return the cosines and the weights
     * @throws ShtException when the library rejects an input
     */
    public static Rings ringWeights(Grid rings) {
        bounded(rings.count(), "count", MAX_RINGS);
        double[] c = new double[rings.count()];
        double[] w = new double[rings.count()];
        Native.call("ring_weights", rings, Native.out(c, 1), Native.out(w, 1));
        return new Rings(c, w);
    }

    /**
     * Return the index of a coefficient in order-first triangular storage.
     *
     * @param top the top degree
     * @param l the degree
     * @param m the order
     * @return the index
     * @throws ShtException when the library rejects an input
     */
    public static long coefficientIndex(int top, int l, int m) {
        long[] o = new long[1];
        Native.call("coefficient_index", (long) top, (long) l, (long) m, Native.size(o));
        return o[0];
    }

    /**
     * Return the work size that a real transform needs, in real elements.
     *
     * @param grid the ring grid
     * @param top the top degree
     * @return the number of real elements
     * @throws ShtException when the library rejects an input
     */
    public static long gridScratchLen(Grid grid, int top) {
        long[] o = new long[1];
        Native.call("grid_scratch_len", grid, (long) top, Native.size(o));
        return o[0];
    }

    /**
     * Return one real map sample, in coefficient units.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @param longitude the longitude in radians
     * @param cosine the cosine of the colatitude, dimensionless
     * @return the sample
     * @throws ShtException when the library rejects an input
     */
    public static double synthesisAt(double[] coefficients, int top, double longitude, double cosine) {
        double[] o = new double[1];
        Native.call("synthesis_at", Native.in(coefficients, 2), (long) top, longitude, cosine, Native.out(o, 1));
        return o[0];
    }

    /**
     * Build a real map from coefficients, ring first and then longitude.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @param grid the ring grid
     * @return the map, in coefficient units
     * @throws ShtException when the library rejects an input
     */
    public static double[] synthesis(double[] coefficients, int top, Grid grid) {
        double[] map = new double[mapLength(grid)];
        double[] scratch = new double[items(gridScratchLen(grid, top), "scratch")];
        Native.call("synthesis", Native.in(coefficients, 2), (long) top, grid, Native.out(map, 1),
            Native.out(scratch, 1));
        return map;
    }

    /**
     * Compute the coefficients of a real map for the orders from 0 up.
     *
     * @param map the map values
     * @param grid the ring grid
     * @param top the top degree
     * @return the interleaved complex coefficients, in map units
     * @throws ShtException when the library rejects an input
     */
    public static double[] analysis(double[] map, Grid grid, int top) {
        double[] c = new double[2 * triangle(top)];
        double[] scratch = new double[items(gridScratchLen(grid, top), "scratch")];
        Native.call("analysis", Native.in(map, 1), grid, (long) top, Native.out(c, 2), Native.out(scratch, 1));
        return c;
    }

    /**
     * Build a real map with the standard uncertainty of each sample.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param top the top degree
     * @param grid the ring grid
     * @return the map and its standard uncertainties
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain synthesisU(double[] coefficients, double[] stdDev, int top, Grid grid) {
        int n = mapLength(grid);
        double[] map = new double[n];
        double[] u = new double[n];
        double[] scratch = new double[items(gridScratchLen(grid, top), "scratch")];
        Native.call("synthesis_u", Native.in(coefficients, 2), Native.in(stdDev, 1), (long) top, grid,
            Native.out(map, 1), Native.out(u, 1), Native.out(scratch, 1));
        return new Uncertain(map, u);
    }

    /**
     * Compute the coefficients of a real map with exact variances and covariances.
     *
     * @param map the map values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param grid the ring grid
     * @param top the top degree
     * @return the interleaved coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain analysisU(double[] map, double[] stdDev, Grid grid, int top) {
        int n = triangle(top);
        double[] c = new double[2 * n];
        double[] v = new double[3 * n];
        double[] scratch = new double[items(gridScratchLen(grid, top), "scratch")];
        Native.call("analysis_u", Native.in(map, 1), Native.in(stdDev, 1), grid, (long) top,
            Native.out(c, 2), Native.out(v, 3), Native.out(scratch, 1));
        return new Uncertain(c, v);
    }

    /**
     * Return the squared Wigner d matrix of degree l, row first.
     *
     * @param l the degree
     * @param beta the angle in radians
     * @return the (2l+1) by (2l+1) dimensionless matrix
     * @throws ShtException when the library rejects an input
     */
    public static double[] wignerD(int l, double beta) {
        bounded(l, "l", MAX_ROTATE);
        double[] o = new double[(2 * l + 1) * (2 * l + 1)];
        Native.call("wigner_d", (long) l, beta, Native.out(o, 1));
        return o;
    }

    /**
     * Rotate coefficients by the Euler angles alpha, beta and gamma. The input array stays unchanged.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @param alpha the first Euler angle in radians
     * @param beta the angle in radians
     * @param gamma the third Euler angle in radians
     * @return the rotated interleaved coefficients
     * @throws ShtException when the library rejects an input
     */
    public static double[] rotate(double[] coefficients, int top, double alpha, double beta, double gamma) {
        bounded(top, "top", MAX_ROTATE);
        double[] c = coefficients.clone();
        double[] scratch = new double[(2 * top + 1) * (2 * top + 1) + 2 * (top + 1)];
        Native.call("rotate", Native.out(c, 2), (long) top, alpha, beta, gamma, Native.out(scratch, 1));
        return c;
    }

    /**
     * Rotate coefficients and propagate sample uncertainties exactly.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param top the top degree
     * @param alpha the first Euler angle in radians
     * @param beta the angle in radians
     * @param gamma the third Euler angle in radians
     * @return the rotated coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain rotateU(double[] coefficients, double[] stdDev, int top, double alpha, double beta, double gamma) {
        bounded(top, "top", MAX_ROTATE);
        double[] c = coefficients.clone();
        double[] v = new double[3 * (c.length / 2)];
        double[] scratch = new double[(2 * top + 1) * (2 * top + 1) + 2 * (top + 1)];
        Native.call("rotate_u", Native.out(c, 2), Native.in(stdDev, 1), (long) top, alpha, beta, gamma,
            Native.out(v, 3), Native.out(scratch, 1));
        return new Uncertain(c, v);
    }

    /**
     * Return the power at each degree, in squared coefficient units.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @return top + 1 power values
     * @throws ShtException when the library rejects an input
     */
    public static double[] powerSpectrum(double[] coefficients, int top) {
        bounded(top, "top", MAX_DEGREE);
        double[] o = new double[top + 1];
        Native.call("power_spectrum", Native.in(coefficients, 2), (long) top, Native.out(o, 1));
        return o;
    }

    /**
     * Return the power with its standard uncertainty and its additive noise bias.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param top the top degree
     * @return the power, its uncertainty and its noise bias
     * @throws ShtException when the library rejects an input
     */
    public static PowerSpectrum powerSpectrumU(double[] coefficients, double[] stdDev, int top) {
        bounded(top, "top", MAX_DEGREE);
        double[] o = new double[top + 1];
        double[] u = new double[top + 1];
        double[] b = new double[top + 1];
        Native.call("power_spectrum_u", Native.in(coefficients, 2), Native.in(stdDev, 1), (long) top,
            Native.out(o, 1), Native.out(u, 1), Native.out(b, 1));
        return new PowerSpectrum(o, u, b);
    }

    /**
     * Return a spin-weighted column without the longitude factor.
     *
     * @param spin the spin weight, from -2 through 2
     * @param m the order
     * @param theta the colatitude in radians
     * @param count the number of items or rings
     * @return the interleaved column values
     * @throws ShtException when the library rejects an input
     */
    public static double[] spinColumn(int spin, int m, double theta, int count) {
        bounded(count, "count", MAX_SPIN + 1L);
        double[] o = new double[count];
        Native.call("spin_column", spin, m, theta, Native.out(o, 1));
        return o;
    }

    /**
     * Return one spin-weighted value without the longitude factor.
     *
     * @param spin the spin weight, from -2 through 2
     * @param m the order
     * @param degree the degree
     * @param theta the colatitude in radians
     * @return the value
     * @throws ShtException when the library rejects an input
     */
    public static double spinValue(int spin, int m, int degree, double theta) {
        bounded(degree, "degree", MAX_SPIN);
        double[] o = new double[1];
        Native.call("spin_value", spin, m, (long) degree, theta, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return triples of cosine, pixel count and first longitude of the equal-area rings.
     *
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @return 3 * (4 * nSide - 1) values
     * @throws ShtException when the library rejects an input
     */
    public static double[] equalAreaRings(int nSide) {
        bounded(nSide, "n_side", MAX_SPIN);
        double[] o = new double[3 * (4 * nSide - 1)];
        Native.call("equal_area_rings", (long) nSide, Native.out(o, 1));
        return o;
    }

    /**
     * Return the work size of a spin transform.
     *
     * @param top the top degree
     * @return 5 * top + 3 elements
     * @throws ShtException when the library rejects an input
     */
    public static long spinScratchLen(int top) {
        long[] o = new long[1];
        Native.call("spin_scratch_len", (long) top, Native.size(o));
        return o[0];
    }

    /**
     * Return the number of pixels of the equal-area grid.
     *
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @return 12 * nSide squared
     * @throws ShtException when the library rejects an input
     */
    public static long equalAreaPixels(int nSide) {
        long[] o = new long[1];
        Native.call("equal_area_pixels", (long) nSide, Native.size(o));
        return o[0];
    }

    /**
     * Return the signed-order index of degree l and order m.
     *
     * @param top the top degree
     * @param l the degree
     * @param m the order
     * @return the index
     * @throws ShtException when the library rejects an input
     */
    public static long spinCoefficientIndex(int top, int l, int m) {
        long[] o = new long[1];
        Native.call("spin_coefficient_index", (long) top, (long) l, m, Native.size(o));
        return o[0];
    }

    /**
     * Build a complex spin map on equal-area rings.
     *
     * @param spin the spin weight, from -2 through 2
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @return the interleaved complex map
     * @throws ShtException when the library rejects an input
     */
    public static double[] spinSynthesis(int spin, double[] coefficients, int top, int nSide) {
        double[] map = new double[2 * pixels(nSide)];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        Native.call("spin_synthesis", spin, Native.in(coefficients, 2), (long) top, (long) nSide,
            Native.out(map, 2), Native.out(scratch, 1));
        return map;
    }

    /**
     * Compute signed-order coefficients from an equal-area complex map.
     *
     * @param spin the spin weight, from -2 through 2
     * @param map the map values
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @param top the top degree
     * @return the interleaved complex coefficients
     * @throws ShtException when the library rejects an input
     */
    public static double[] spinAnalysis(int spin, double[] map, int nSide, int top) {
        double[] c = new double[2 * square(top)];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        Native.call("spin_analysis", spin, Native.in(map, 2), (long) nSide, (long) top,
            Native.out(c, 2), Native.out(scratch, 1));
        return c;
    }

    /**
     * Compute signed-order coefficients with residual corrections.
     *
     * @param spin the spin weight, from -2 through 2
     * @param map the map values
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @param top the top degree
     * @param iterations the number of residual corrections
     * @return the interleaved complex coefficients
     * @throws ShtException when the library rejects an input
     */
    public static double[] spinAnalysisRefined(int spin, double[] map, int nSide, int top, int iterations) {
        bounded(iterations, "iterations", Integer.MAX_VALUE);
        double[] c = new double[2 * square(top)];
        double[] residual = new double[map.length];
        double[] delta = new double[c.length];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        Native.call("spin_analysis_refined", spin, Native.in(map, 2), (long) nSide, (long) top, (long) iterations,
            Native.out(c, 2), Native.out(residual, 2), Native.out(delta, 2), Native.out(scratch, 1));
        return c;
    }

    /**
     * Build a complex spin map with exact variances and covariances.
     *
     * @param spin the spin weight, from -2 through 2
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param top the top degree
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @return the interleaved map and its variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain spinSynthesisU(int spin, double[] coefficients, double[] stdDev, int top, int nSide) {
        int n = pixels(nSide);
        double[] map = new double[2 * n];
        double[] v = new double[3 * n];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        Native.call("spin_synthesis_u", spin, Native.in(coefficients, 2), Native.in(stdDev, 1), (long) top,
            (long) nSide, Native.out(map, 2), Native.out(v, 3), Native.out(scratch, 1));
        return new Uncertain(map, v);
    }

    /**
     * Compute signed-order coefficients with exact variances and covariances.
     *
     * @param spin the spin weight, from -2 through 2
     * @param map the map values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @param top the top degree
     * @return the interleaved coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain spinAnalysisU(int spin, double[] map, double[] stdDev, int nSide, int top) {
        int n = square(top);
        double[] c = new double[2 * n];
        double[] v = new double[3 * n];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        Native.call("spin_analysis_u", spin, Native.in(map, 2), Native.in(stdDev, 1), (long) nSide, (long) top,
            Native.out(c, 2), Native.out(v, 3), Native.out(scratch, 1));
        return new Uncertain(c, v);
    }

    /**
     * Turn a complex value and its variance into amplitude and phase with uncertainties.
     *
     * @param re the real part
     * @param im the imaginary part
     * @param variance the variance of the real part, of the imaginary part and their covariance
     * @return the amplitude, the phase and their standard uncertainties
     * @throws ShtException when the library rejects an input
     */
    public static PolarResult polar(double re, double im, double[] variance) {
        if (variance.length != 3) {
            throw new ShtException(ErrorKind.LENGTH, "variance", "must have three values");
        }
        double[] o = new double[4];
        Native.call("polar", Native.val(re, im), Native.val(variance), Native.out(o, 4));
        return new PolarResult(o[0], o[1], o[2], o[3]);
    }


    /**
     * Ring cosines and weights.
     *
     * @param cosines the dimensionless cosines
     * @param weights the quadrature weights
     */
    public record Rings(double[] cosines, double[] weights) {
    }

    /**
     * A result with its uncertainty.
     *
     * @param value the values; complex values are interleaved real and imaginary
     * @param uncertainty the standard uncertainties, or the variance triples (real, imaginary, covariance)
     */
    public record Uncertain(double[] value, double[] uncertainty) {
    }

    /**
     * Power with its uncertainty and noise bias.
     *
     * @param power the power at each degree
     * @param uncertainty the standard uncertainty of each power
     * @param noiseBias the additive noise bias of each power
     */
    public record PowerSpectrum(double[] power, double[] uncertainty, double[] noiseBias) {
    }

    /**
     * Amplitude and phase with uncertainties.
     *
     * @param amplitude the amplitude, in the unit of the value
     * @param amplitudeStdDev the standard uncertainty of the amplitude
     * @param phase the phase in radians
     * @param phaseStdDev the standard uncertainty of the phase in radians
     */
    public record PolarResult(double amplitude, double amplitudeStdDev, double phase, double phaseStdDev) {
    }
    /**
     * Return ring cosines and quadrature weights of Gauss-Legendre rings. The weights integrate over the cosine. This form uses float.
     *
     * @param count the number of items or rings
     * @return the cosines and the weights
     * @throws ShtException when the library rejects an input
     */
    public static Rings32 gaussLegendreRingsF32(int count) {
        bounded(count, "count", MAX_RINGS);
        float[] c = new float[count];
        float[] w = new float[count];
        Native.call("gauss_legendre_rings_f32", Native.out(c, 1), Native.out(w, 1));
        return new Rings32(c, w);
    }

    /**
     * Return normalized associated Legendre values for the degrees m through m + count - 1. This form uses float.
     *
     * @param m the order
     * @param cosine the cosine of the colatitude, dimensionless
     * @param count the number of items or rings
     * @return the dimensionless values
     * @throws ShtException when the library rejects an input
     */
    public static float[] legendreColumn(int m, float cosine, int count) {
        bounded(m, "m", MAX_DEGREE);
        bounded(count, "count", MAX_DEGREE + 1L);
        float[] o = new float[count];
        Native.call("legendre_column_f32", (long) m, cosine, Native.out(o, 1));
        return o;
    }

    /**
     * Return the normalized associated Legendre value of one degree. This form uses float.
     *
     * @param m the order
     * @param degree the degree
     * @param x the cosine argument, dimensionless
     * @return the dimensionless value
     * @throws ShtException when the library rejects an input
     */
    public static float legendreValue(int m, int degree, float x) {
        bounded(m, "m", MAX_DEGREE);
        bounded(degree, "degree", MAX_DEGREE);
        float[] o = new float[1];
        Native.call("legendre_value_f32", (long) m, (long) degree, x, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return ring cosines and quadrature weights of the selected ring family. This form uses float.
     *
     * @param rings the grid; its longitudes field is ignored
     * @return the cosines and the weights
     * @throws ShtException when the library rejects an input
     */
    public static Rings32 ringWeightsF32(Grid rings) {
        bounded(rings.count(), "count", MAX_RINGS);
        float[] c = new float[rings.count()];
        float[] w = new float[rings.count()];
        Native.call("ring_weights_f32", rings, Native.out(c, 1), Native.out(w, 1));
        return new Rings32(c, w);
    }

    /**
     * Return the index of a coefficient in order-first triangular storage. This form uses float.
     *
     * @param top the top degree
     * @param l the degree
     * @param m the order
     * @return the index
     * @throws ShtException when the library rejects an input
     */
    public static long coefficientIndexF32(int top, int l, int m) {
        long[] o = new long[1];
        Native.call("coefficient_index_f32", (long) top, (long) l, (long) m, Native.size(o));
        return o[0];
    }

    /**
     * Return the work size that a real transform needs, in real elements. This form uses float.
     *
     * @param grid the ring grid
     * @param top the top degree
     * @return the number of real elements
     * @throws ShtException when the library rejects an input
     */
    public static long gridScratchLenF32(Grid grid, int top) {
        long[] o = new long[1];
        Native.call("grid_scratch_len_f32", grid, (long) top, Native.size(o));
        return o[0];
    }

    /**
     * Return one real map sample, in coefficient units. This form uses float.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @param longitude the longitude in radians
     * @param cosine the cosine of the colatitude, dimensionless
     * @return the sample
     * @throws ShtException when the library rejects an input
     */
    public static float synthesisAt(float[] coefficients, int top, float longitude, float cosine) {
        float[] o = new float[1];
        Native.call("synthesis_at_f32", Native.in(coefficients, 2), (long) top, longitude, cosine, Native.out(o, 1));
        return o[0];
    }

    /**
     * Build a real map from coefficients, ring first and then longitude. This form uses float.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @param grid the ring grid
     * @return the map, in coefficient units
     * @throws ShtException when the library rejects an input
     */
    public static float[] synthesis(float[] coefficients, int top, Grid grid) {
        float[] map = new float[mapLength(grid)];
        float[] scratch = new float[items(gridScratchLenF32(grid, top), "scratch")];
        Native.call("synthesis_f32", Native.in(coefficients, 2), (long) top, grid, Native.out(map, 1),
            Native.out(scratch, 1));
        return map;
    }

    /**
     * Compute the coefficients of a real map for the orders from 0 up. This form uses float.
     *
     * @param map the map values
     * @param grid the ring grid
     * @param top the top degree
     * @return the interleaved complex coefficients, in map units
     * @throws ShtException when the library rejects an input
     */
    public static float[] analysis(float[] map, Grid grid, int top) {
        float[] c = new float[2 * triangle(top)];
        float[] scratch = new float[items(gridScratchLenF32(grid, top), "scratch")];
        Native.call("analysis_f32", Native.in(map, 1), grid, (long) top, Native.out(c, 2), Native.out(scratch, 1));
        return c;
    }

    /**
     * Build a real map with the standard uncertainty of each sample. This form uses float.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param top the top degree
     * @param grid the ring grid
     * @return the map and its standard uncertainties
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 synthesisU(float[] coefficients, float[] stdDev, int top, Grid grid) {
        int n = mapLength(grid);
        float[] map = new float[n];
        float[] u = new float[n];
        float[] scratch = new float[items(gridScratchLenF32(grid, top), "scratch")];
        Native.call("synthesis_u_f32", Native.in(coefficients, 2), Native.in(stdDev, 1), (long) top, grid,
            Native.out(map, 1), Native.out(u, 1), Native.out(scratch, 1));
        return new Uncertain32(map, u);
    }

    /**
     * Compute the coefficients of a real map with exact variances and covariances. This form uses float.
     *
     * @param map the map values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param grid the ring grid
     * @param top the top degree
     * @return the interleaved coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 analysisU(float[] map, float[] stdDev, Grid grid, int top) {
        int n = triangle(top);
        float[] c = new float[2 * n];
        float[] v = new float[3 * n];
        float[] scratch = new float[items(gridScratchLenF32(grid, top), "scratch")];
        Native.call("analysis_u_f32", Native.in(map, 1), Native.in(stdDev, 1), grid, (long) top,
            Native.out(c, 2), Native.out(v, 3), Native.out(scratch, 1));
        return new Uncertain32(c, v);
    }

    /**
     * Return the squared Wigner d matrix of degree l, row first. This form uses float.
     *
     * @param l the degree
     * @param beta the angle in radians
     * @return the (2l+1) by (2l+1) dimensionless matrix
     * @throws ShtException when the library rejects an input
     */
    public static float[] wignerD(int l, float beta) {
        bounded(l, "l", MAX_ROTATE);
        float[] o = new float[(2 * l + 1) * (2 * l + 1)];
        Native.call("wigner_d_f32", (long) l, beta, Native.out(o, 1));
        return o;
    }

    /**
     * Rotate coefficients by the Euler angles alpha, beta and gamma. The input array stays unchanged. This form uses float.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @param alpha the first Euler angle in radians
     * @param beta the angle in radians
     * @param gamma the third Euler angle in radians
     * @return the rotated interleaved coefficients
     * @throws ShtException when the library rejects an input
     */
    public static float[] rotate(float[] coefficients, int top, float alpha, float beta, float gamma) {
        bounded(top, "top", MAX_ROTATE);
        float[] c = coefficients.clone();
        float[] scratch = new float[(2 * top + 1) * (2 * top + 1) + 2 * (top + 1)];
        Native.call("rotate_f32", Native.out(c, 2), (long) top, alpha, beta, gamma, Native.out(scratch, 1));
        return c;
    }

    /**
     * Rotate coefficients and propagate sample uncertainties exactly. This form uses float.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param top the top degree
     * @param alpha the first Euler angle in radians
     * @param beta the angle in radians
     * @param gamma the third Euler angle in radians
     * @return the rotated coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 rotateU(float[] coefficients, float[] stdDev, int top, float alpha, float beta, float gamma) {
        bounded(top, "top", MAX_ROTATE);
        float[] c = coefficients.clone();
        float[] v = new float[3 * (c.length / 2)];
        float[] scratch = new float[(2 * top + 1) * (2 * top + 1) + 2 * (top + 1)];
        Native.call("rotate_u_f32", Native.out(c, 2), Native.in(stdDev, 1), (long) top, alpha, beta, gamma,
            Native.out(v, 3), Native.out(scratch, 1));
        return new Uncertain32(c, v);
    }

    /**
     * Return the power at each degree, in squared coefficient units. This form uses float.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @return top + 1 power values
     * @throws ShtException when the library rejects an input
     */
    public static float[] powerSpectrum(float[] coefficients, int top) {
        bounded(top, "top", MAX_DEGREE);
        float[] o = new float[top + 1];
        Native.call("power_spectrum_f32", Native.in(coefficients, 2), (long) top, Native.out(o, 1));
        return o;
    }

    /**
     * Return the power with its standard uncertainty and its additive noise bias. This form uses float.
     *
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param top the top degree
     * @return the power, its uncertainty and its noise bias
     * @throws ShtException when the library rejects an input
     */
    public static PowerSpectrum32 powerSpectrumU(float[] coefficients, float[] stdDev, int top) {
        bounded(top, "top", MAX_DEGREE);
        float[] o = new float[top + 1];
        float[] u = new float[top + 1];
        float[] b = new float[top + 1];
        Native.call("power_spectrum_u_f32", Native.in(coefficients, 2), Native.in(stdDev, 1), (long) top,
            Native.out(o, 1), Native.out(u, 1), Native.out(b, 1));
        return new PowerSpectrum32(o, u, b);
    }

    /**
     * Return a spin-weighted column without the longitude factor. This form uses float.
     *
     * @param spin the spin weight, from -2 through 2
     * @param m the order
     * @param theta the colatitude in radians
     * @param count the number of items or rings
     * @return the interleaved column values
     * @throws ShtException when the library rejects an input
     */
    public static float[] spinColumn(int spin, int m, float theta, int count) {
        bounded(count, "count", MAX_SPIN + 1L);
        float[] o = new float[count];
        Native.call("spin_column_f32", spin, m, theta, Native.out(o, 1));
        return o;
    }

    /**
     * Return one spin-weighted value without the longitude factor. This form uses float.
     *
     * @param spin the spin weight, from -2 through 2
     * @param m the order
     * @param degree the degree
     * @param theta the colatitude in radians
     * @return the value
     * @throws ShtException when the library rejects an input
     */
    public static float spinValue(int spin, int m, int degree, float theta) {
        bounded(degree, "degree", MAX_SPIN);
        float[] o = new float[1];
        Native.call("spin_value_f32", spin, m, (long) degree, theta, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return triples of cosine, pixel count and first longitude of the equal-area rings. This form uses float.
     *
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @return 3 * (4 * nSide - 1) values
     * @throws ShtException when the library rejects an input
     */
    public static float[] equalAreaRingsF32(int nSide) {
        bounded(nSide, "n_side", MAX_SPIN);
        float[] o = new float[3 * (4 * nSide - 1)];
        Native.call("equal_area_rings_f32", (long) nSide, Native.out(o, 1));
        return o;
    }

    /**
     * Return the work size of a spin transform. This form uses float.
     *
     * @param top the top degree
     * @return 5 * top + 3 elements
     * @throws ShtException when the library rejects an input
     */
    public static long spinScratchLenF32(int top) {
        long[] o = new long[1];
        Native.call("spin_scratch_len_f32", (long) top, Native.size(o));
        return o[0];
    }

    /**
     * Return the number of pixels of the equal-area grid. This form uses float.
     *
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @return 12 * nSide squared
     * @throws ShtException when the library rejects an input
     */
    public static long equalAreaPixelsF32(int nSide) {
        long[] o = new long[1];
        Native.call("equal_area_pixels_f32", (long) nSide, Native.size(o));
        return o[0];
    }

    /**
     * Return the signed-order index of degree l and order m. This form uses float.
     *
     * @param top the top degree
     * @param l the degree
     * @param m the order
     * @return the index
     * @throws ShtException when the library rejects an input
     */
    public static long spinCoefficientIndexF32(int top, int l, int m) {
        long[] o = new long[1];
        Native.call("spin_coefficient_index_f32", (long) top, (long) l, m, Native.size(o));
        return o[0];
    }

    /**
     * Build a complex spin map on equal-area rings. This form uses float.
     *
     * @param spin the spin weight, from -2 through 2
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param top the top degree
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @return the interleaved complex map
     * @throws ShtException when the library rejects an input
     */
    public static float[] spinSynthesis(int spin, float[] coefficients, int top, int nSide) {
        float[] map = new float[2 * pixels(nSide)];
        float[] scratch = new float[items(spinScratchLenF32(top), "scratch")];
        Native.call("spin_synthesis_f32", spin, Native.in(coefficients, 2), (long) top, (long) nSide,
            Native.out(map, 2), Native.out(scratch, 1));
        return map;
    }

    /**
     * Compute signed-order coefficients from an equal-area complex map. This form uses float.
     *
     * @param spin the spin weight, from -2 through 2
     * @param map the map values
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @param top the top degree
     * @return the interleaved complex coefficients
     * @throws ShtException when the library rejects an input
     */
    public static float[] spinAnalysis(int spin, float[] map, int nSide, int top) {
        float[] c = new float[2 * square(top)];
        float[] scratch = new float[items(spinScratchLenF32(top), "scratch")];
        Native.call("spin_analysis_f32", spin, Native.in(map, 2), (long) nSide, (long) top,
            Native.out(c, 2), Native.out(scratch, 1));
        return c;
    }

    /**
     * Compute signed-order coefficients with residual corrections. This form uses float.
     *
     * @param spin the spin weight, from -2 through 2
     * @param map the map values
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @param top the top degree
     * @param iterations the number of residual corrections
     * @return the interleaved complex coefficients
     * @throws ShtException when the library rejects an input
     */
    public static float[] spinAnalysisRefined(int spin, float[] map, int nSide, int top, int iterations) {
        bounded(iterations, "iterations", Integer.MAX_VALUE);
        float[] c = new float[2 * square(top)];
        float[] residual = new float[map.length];
        float[] delta = new float[c.length];
        float[] scratch = new float[items(spinScratchLenF32(top), "scratch")];
        Native.call("spin_analysis_refined_f32", spin, Native.in(map, 2), (long) nSide, (long) top, (long) iterations,
            Native.out(c, 2), Native.out(residual, 2), Native.out(delta, 2), Native.out(scratch, 1));
        return c;
    }

    /**
     * Build a complex spin map with exact variances and covariances. This form uses float.
     *
     * @param spin the spin weight, from -2 through 2
     * @param coefficients the complex coefficients as interleaved real and imaginary values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param top the top degree
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @return the interleaved map and its variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 spinSynthesisU(int spin, float[] coefficients, float[] stdDev, int top, int nSide) {
        int n = pixels(nSide);
        float[] map = new float[2 * n];
        float[] v = new float[3 * n];
        float[] scratch = new float[items(spinScratchLenF32(top), "scratch")];
        Native.call("spin_synthesis_u_f32", spin, Native.in(coefficients, 2), Native.in(stdDev, 1), (long) top,
            (long) nSide, Native.out(map, 2), Native.out(v, 3), Native.out(scratch, 1));
        return new Uncertain32(map, v);
    }

    /**
     * Compute signed-order coefficients with exact variances and covariances. This form uses float.
     *
     * @param spin the spin weight, from -2 through 2
     * @param map the map values
     * @param stdDev one standard uncertainty for all values, or one for each value
     * @param nSide the n_side of the equal-area grid, from 1 through 4096
     * @param top the top degree
     * @return the interleaved coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 spinAnalysisU(int spin, float[] map, float[] stdDev, int nSide, int top) {
        int n = square(top);
        float[] c = new float[2 * n];
        float[] v = new float[3 * n];
        float[] scratch = new float[items(spinScratchLenF32(top), "scratch")];
        Native.call("spin_analysis_u_f32", spin, Native.in(map, 2), Native.in(stdDev, 1), (long) nSide, (long) top,
            Native.out(c, 2), Native.out(v, 3), Native.out(scratch, 1));
        return new Uncertain32(c, v);
    }

    /**
     * Turn a complex value and its variance into amplitude and phase with uncertainties. This form uses float.
     *
     * @param re the real part
     * @param im the imaginary part
     * @param variance the variance of the real part, of the imaginary part and their covariance
     * @return the amplitude, the phase and their standard uncertainties
     * @throws ShtException when the library rejects an input
     */
    public static PolarResult32 polar(float re, float im, float[] variance) {
        if (variance.length != 3) {
            throw new ShtException(ErrorKind.LENGTH, "variance", "must have three values");
        }
        float[] o = new float[4];
        Native.call("polar_f32", Native.val(re, im), Native.val(variance), Native.out(o, 4));
        return new PolarResult32(o[0], o[1], o[2], o[3]);
    }


    /**
     * Ring cosines and weights.
     *
     * @param cosines the dimensionless cosines
     * @param weights the quadrature weights
     */
    public record Rings32(float[] cosines, float[] weights) {
    }

    /**
     * A result with its uncertainty.
     *
     * @param value the values; complex values are interleaved real and imaginary
     * @param uncertainty the standard uncertainties, or the variance triples (real, imaginary, covariance)
     */
    public record Uncertain32(float[] value, float[] uncertainty) {
    }

    /**
     * Power with its uncertainty and noise bias.
     *
     * @param power the power at each degree
     * @param uncertainty the standard uncertainty of each power
     * @param noiseBias the additive noise bias of each power
     */
    public record PowerSpectrum32(float[] power, float[] uncertainty, float[] noiseBias) {
    }

    /**
     * Amplitude and phase with uncertainties.
     *
     * @param amplitude the amplitude, in the unit of the value
     * @param amplitudeStdDev the standard uncertainty of the amplitude
     * @param phase the phase in radians
     * @param phaseStdDev the standard uncertainty of the phase in radians
     */
    public record PolarResult32(float amplitude, float amplitudeStdDev, float phase, float phaseStdDev) {
    }
}
