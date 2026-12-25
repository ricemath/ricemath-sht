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

    private static long[] edges(int[] edges) {
        long[] e = new long[edges.length];
        for (int i = 0; i < e.length; i++) {
            if (edges[i] < 0) {
                throw new ShtException(ErrorKind.INVALID, "edges", "out of range");
            }
            e[i] = edges[i];
        }
        return e;
    }

    /**
     * The north and east parts of a wind map.
     *
     * @param north the north part
     * @param east the east part
     */
    public record Wind(double[] north, double[] east) {
    }

    /**
     * The north and east parts of a wind map, single precision.
     *
     * @param north the north part
     * @param east the east part
     */
    public record Wind32(float[] north, float[] east) {
    }

    /**
     * The gradient and curl coefficients of a wind map.
     *
     * @param gradient the gradient coefficients
     * @param curl the curl coefficients
     */
    public record VectorCoefficients(double[] gradient, double[] curl) {
    }

    /**
     * The gradient and curl coefficients of a wind map, single precision.
     *
     * @param gradient the gradient coefficients
     * @param curl the curl coefficients
     */
    public record VectorCoefficients32(float[] gradient, float[] curl) {
    }

    /**
     * The Wigner 3j symbols of a family.
     *
     * @param first the smallest third degree
     * @param values the symbols
     */
    public record Wigner3jFamily(int first, double[] values) {
    }

    /**
     * The Wigner 3j symbols of a family, single precision.
     *
     * @param first the smallest third degree
     * @param values the symbols
     */
    public record Wigner3jFamily32(int first, float[] values) {
    }

    /**
     * Return the number of complex work items of the vector functions.
     *
     * @param top the top degree
     * @param nSide the pixel side count
     * @return the number of complex work items
     * @throws ShtException when the library rejects an input
     */
    public static long vectorWorkLen(int top, int nSide) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        long[] o = new long[1];
        Native.call("vector_work_len", (long) top, (long) nSide, Native.size(o));
        return o[0];
    }

    /**
     * Return the north and east parts of a wind map from gradient and curl coefficients.
     *
     * @param gradient the gradient coefficients, interleaved real and imaginary
     * @param curl the curl coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @param nSide the pixel side count
     * @return the north and east parts
     * @throws ShtException when the library rejects an input
     */
    public static Wind vectorSynthesis(double[] gradient, double[] curl, int top, double radius, int nSide) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        double[] work = new double[2 * items(vectorWorkLen(top, nSide), "work")];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        int n = pixels(nSide);
        double[] north = new double[n];
        double[] east = new double[n];
        Native.call("vector_synthesis", Native.in(gradient, 2), Native.in(curl, 2), (long) top, radius, (long) nSide,
            Native.out(north, 1), Native.out(east, 1), Native.out(work, 2), Native.out(scratch, 1));
        return new Wind(north, east);
    }

    /**
     * Return the north and east parts of the gradient of a scalar field.
     *
     * @param coefficients the scalar coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @param nSide the pixel side count
     * @return the north and east parts
     * @throws ShtException when the library rejects an input
     */
    public static Wind gradientField(double[] coefficients, int top, double radius, int nSide) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        double[] work = new double[2 * items(vectorWorkLen(top, nSide), "work")];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        int n = pixels(nSide);
        double[] north = new double[n];
        double[] east = new double[n];
        Native.call("gradient_field", Native.in(coefficients, 2), (long) top, radius, (long) nSide,
            Native.out(north, 1), Native.out(east, 1), Native.out(work, 2), Native.out(scratch, 1));
        return new Wind(north, east);
    }

    /**
     * Return the gradient and curl coefficients of a wind map.
     *
     * @param north the north part of the wind map
     * @param east the east part of the wind map
     * @param nSide the pixel side count
     * @param top the top degree
     * @param radius the sphere radius
     * @param iterations the refinement count; 0 is the plain call
     * @return the gradient and curl coefficients
     * @throws ShtException when the library rejects an input
     */
    public static VectorCoefficients vectorAnalysis(double[] north, double[] east, int nSide, int top, double radius, int iterations) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        double[] work = new double[2 * items(vectorWorkLen(top, nSide), "work")];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        int n = 2 * triangle(top);
        double[] gradient = new double[n];
        double[] curl = new double[n];
        Native.call("vector_analysis", Native.in(north, 1), Native.in(east, 1), (long) nSide, (long) top, radius, (long) iterations,
            Native.out(gradient, 2), Native.out(curl, 2), Native.out(work, 2), Native.out(scratch, 1));
        return new VectorCoefficients(gradient, curl);
    }

    /**
     * Return the coefficients of the divergence of a wind map.
     *
     * @param north the north part of the wind map
     * @param east the east part of the wind map
     * @param nSide the pixel side count
     * @param top the top degree
     * @param radius the sphere radius
     * @param iterations the refinement count; 0 is the plain call
     * @return the coefficients of the divergence
     * @throws ShtException when the library rejects an input
     */
    public static double[] divergence(double[] north, double[] east, int nSide, int top, double radius, int iterations) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        double[] work = new double[2 * items(vectorWorkLen(top, nSide), "work")];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        double[] o = new double[2 * triangle(top)];
        Native.call("divergence", Native.in(north, 1), Native.in(east, 1), (long) nSide, (long) top, radius, (long) iterations,
            Native.out(o, 2), Native.out(work, 2), Native.out(scratch, 1));
        return o;
    }

    /**
     * Return the coefficients of the vertical curl of a wind map.
     *
     * @param north the north part of the wind map
     * @param east the east part of the wind map
     * @param nSide the pixel side count
     * @param top the top degree
     * @param radius the sphere radius
     * @param iterations the refinement count; 0 is the plain call
     * @return the coefficients of the vertical curl
     * @throws ShtException when the library rejects an input
     */
    public static double[] verticalCurl(double[] north, double[] east, int nSide, int top, double radius, int iterations) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        double[] work = new double[2 * items(vectorWorkLen(top, nSide), "work")];
        double[] scratch = new double[items(spinScratchLen(top), "scratch")];
        double[] o = new double[2 * triangle(top)];
        Native.call("vertical_curl", Native.in(north, 1), Native.in(east, 1), (long) nSide, (long) top, radius, (long) iterations,
            Native.out(o, 2), Native.out(work, 2), Native.out(scratch, 1));
        return o;
    }

    /**
     * Return the Laplacian.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @return the new coefficients
     * @throws ShtException when the library rejects an input
     */
    public static double[] laplacian(double[] coefficients, int top, double radius) {
        bounded(top, "top", MAX_SPIN);
        double[] c = coefficients.clone();
        Native.call("laplacian", Native.out(c, 2), (long) top, radius);
        return c;
    }

    /**
     * Return the Laplacian and its exact variances.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param stdDev one standard deviation for all values, or one for each value
     * @param top the top degree
     * @param radius the sphere radius
     * @return the coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain laplacianU(double[] coefficients, double[] stdDev, int top, double radius) {
        bounded(top, "top", MAX_SPIN);
        double[] c = coefficients.clone();
        double[] u = new double[3 * (c.length / 2)];
        Native.call("laplacian_u", Native.out(c, 2), Native.in(stdDev, 1), (long) top, radius, Native.out(u, 3));
        return new Uncertain(c, u);
    }

    /**
     * Return the inverse Laplacian, with degree 0 set to zero.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @return the new coefficients
     * @throws ShtException when the library rejects an input
     */
    public static double[] inverseLaplacian(double[] coefficients, int top, double radius) {
        bounded(top, "top", MAX_SPIN);
        double[] c = coefficients.clone();
        Native.call("inverse_laplacian", Native.out(c, 2), (long) top, radius);
        return c;
    }

    /**
     * Return the inverse Laplacian, with degree 0 set to zero and its exact variances.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param stdDev one standard deviation for all values, or one for each value
     * @param top the top degree
     * @param radius the sphere radius
     * @return the coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain inverseLaplacianU(double[] coefficients, double[] stdDev, int top, double radius) {
        bounded(top, "top", MAX_SPIN);
        double[] c = coefficients.clone();
        double[] u = new double[3 * (c.length / 2)];
        Native.call("inverse_laplacian_u", Native.out(c, 2), Native.in(stdDev, 1), (long) top, radius, Native.out(u, 3));
        return new Uncertain(c, u);
    }

    /**
     * Return the field smoothed by a Gaussian.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @param sigma the Gaussian width in radians
     * @return the new coefficients
     * @throws ShtException when the library rejects an input
     */
    public static double[] gaussianSmooth(double[] coefficients, int top, double radius, double sigma) {
        bounded(top, "top", MAX_SPIN);
        double[] c = coefficients.clone();
        Native.call("gaussian_smooth", Native.out(c, 2), (long) top, radius, sigma);
        return c;
    }

    /**
     * Return the field smoothed by a Gaussian and its exact variances.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param stdDev one standard deviation for all values, or one for each value
     * @param top the top degree
     * @param radius the sphere radius
     * @param sigma the Gaussian width in radians
     * @return the coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain gaussianSmoothU(double[] coefficients, double[] stdDev, int top, double radius, double sigma) {
        bounded(top, "top", MAX_SPIN);
        double[] c = coefficients.clone();
        double[] u = new double[3 * (c.length / 2)];
        Native.call("gaussian_smooth_u", Native.out(c, 2), Native.in(stdDev, 1), (long) top, radius, sigma, Native.out(u, 3));
        return new Uncertain(c, u);
    }

    /**
     * Return one Wigner 3j symbol. A forbidden combination gives 0.
     *
     * @param j1 a degree
     * @param j2 a degree
     * @param j3 a degree
     * @param m1 an order
     * @param m2 an order
     * @param m3 an order
     * @return the symbol
     * @throws ShtException when the library rejects an input
     */
    public static double wigner3j(int j1, int j2, int j3, int m1, int m2, int m3) {
        double[] o = new double[1];
        Native.call("wigner_3j", (long) j1, (long) j2, (long) j3, (long) m1, (long) m2, (long) m3, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return the smallest third degree and the number of third degrees of a family.
     *
     * @param j1 a degree
     * @param j2 a degree
     * @param m1 an order
     * @param m2 an order
     * @return the smallest j3 and the count
     * @throws ShtException when the library rejects an input
     */
    public static int[] wigner3jRange(int j1, int j2, int m1, int m2) {
        long[] o = new long[2];
        Native.call("wigner_3j_range", (long) j1, (long) j2, (long) m1, (long) m2, Native.size(o));
        return new int[] {(int) o[0], (int) o[1]};
    }

    /**
     * Return the symbols of every third degree, with the smallest one.
     *
     * @param j1 a degree
     * @param j2 a degree
     * @param m1 an order
     * @param m2 an order
     * @return the smallest j3 and the symbols
     * @throws ShtException when the library rejects an input
     */
    public static Wigner3jFamily wigner3jAll(int j1, int j2, int m1, int m2) {
        int count = wigner3jRange(j1, j2, m1, m2)[1];
        double[] o = new double[count];
        long[] first = new long[1];
        Native.call("wigner_3j_all", (long) j1, (long) j2, (long) m1, (long) m2, Native.out(o, 1), Native.size(first));
        return new Wigner3jFamily((int) first[0], o);
    }

    /**
     * Return one Clebsch-Gordan coefficient.
     *
     * @param j1 a degree
     * @param m1 an order
     * @param j2 a degree
     * @param m2 an order
     * @param j a degree
     * @param m an order
     * @return the coefficient
     * @throws ShtException when the library rejects an input
     */
    public static double clebschGordan(int j1, int m1, int j2, int m2, int j, int m) {
        double[] o = new double[1];
        Native.call("clebsch_gordan", (long) j1, (long) m1, (long) j2, (long) m2, (long) j, (long) m, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return the integral of three spherical harmonics.
     *
     * @param l1 a degree
     * @param l2 a degree
     * @param l3 a degree
     * @param m1 an order
     * @param m2 an order
     * @param m3 an order
     * @return the coefficient
     * @throws ShtException when the library rejects an input
     */
    public static double gaunt(int l1, int l2, int l3, int m1, int m2, int m3) {
        double[] o = new double[1];
        Native.call("gaunt", (long) l1, (long) l2, (long) l3, (long) m1, (long) m2, (long) m3, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return the coupling matrix of a mask spectrum, row by row.
     *
     * @param w the mask power spectrum
     * @param top the top degree, at most 1023
     * @return the (top + 1) squared matrix values
     * @throws ShtException when the library rejects an input
     */
    public static double[] maskCoupling(double[] w, int top) {
        bounded(top, "top", 1023);
        double[] o = new double[(top + 1) * (top + 1)];
        Native.call("mask_coupling", Native.in(w, 1), (long) top, Native.out(o, 1));
        return o;
    }

    /**
     * Return the coupling matrix averaged over the degree bins.
     *
     * @param m the coupling matrix
     * @param top the top degree
     * @param edges the ascending bin edges
     * @return one row and column for each bin
     * @throws ShtException when the library rejects an input
     */
    public static double[] binMatrix(double[] m, int top, int[] edges) {
        bounded(top, "top", 1023);
        long[] e = edges(edges);
        int n = Math.max(e.length - 1, 0);
        double[] o = new double[n * n];
        Native.call("bin_matrix", Native.in(m, 1), (long) top, new Native.Slice(e, 1, false), Native.out(o, 1));
        return o;
    }

    /**
     * Return the mean of a spectrum in each degree bin.
     *
     * @param c the spectrum
     * @param edges the ascending bin edges
     * @return one value for each bin
     * @throws ShtException when the library rejects an input
     */
    public static double[] binSpectrum(double[] c, int[] edges) {
        long[] e = edges(edges);
        double[] o = new double[Math.max(e.length - 1, 0)];
        Native.call("bin_spectrum", Native.in(c, 1), new Native.Slice(e, 1, false), Native.out(o, 1));
        return o;
    }

    /**
     * Return the number of double work items of decouple.
     *
     * @param n the number of bins
     * @return the number of work items
     * @throws ShtException when the library rejects an input
     */
    public static long decoupleWorkLen(int n) {
        bounded(n, "n", 1023);
        long[] o = new long[1];
        Native.call("decouple_work_len", (long) n, Native.size(o));
        return o[0];
    }

    /**
     * Return the sky spectrum from a binned coupling matrix and a measured spectrum.
     *
     * @param k the binned coupling matrix, n by n
     * @param n the number of bins
     * @param c the measured binned spectrum
     * @return the sky spectrum
     * @throws ShtException when the library rejects an input
     */
    public static double[] decouple(double[] k, int n, double[] c) {
        bounded(n, "n", 1023);
        double[] work = new double[2 * n * n];
        double[] o = new double[n];
        Native.call("decouple", Native.in(k, 1), (long) n, Native.in(c, 1), Native.out(work, 1), Native.out(o, 1));
        return o;
    }

    /**
     * Return the sky spectrum and its exact standard deviation.
     *
     * @param k the binned coupling matrix, n by n
     * @param n the number of bins
     * @param c the measured binned spectrum
     * @param stdDev the standard deviation of the measured spectrum
     * @return the spectrum and its standard deviation
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain decoupleU(double[] k, int n, double[] c, double[] stdDev) {
        bounded(n, "n", 1023);
        double[] work = new double[2 * n * n];
        double[] o = new double[n];
        double[] u = new double[n];
        Native.call("decouple_u", Native.in(k, 1), (long) n, Native.in(c, 1), Native.in(stdDev, 1), Native.out(work, 1),
            Native.out(o, 1), Native.out(u, 1));
        return new Uncertain(o, u);
    }

    /**
     * Return the apodised cap mask at one colatitude.
     *
     * @param theta the colatitude in radians
     * @param radius the cap radius in radians
     * @param width the edge width in radians
     * @return the mask value
     * @throws ShtException when the library rejects an input
     */
    public static double apodisedCap(double theta, double radius, double width) {
        double[] o = new double[1];
        Native.call("apodised_cap", theta, radius, width, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return the number of double work items of apodisedCapSpectrum.
     *
     * @param top the top degree
     * @return the number of work items
     * @throws ShtException when the library rejects an input
     */
    public static long apodisedCapWorkLen(int top) {
        bounded(top, "top", 2046);
        long[] o = new long[1];
        Native.call("apodised_cap_work_len", (long) top, Native.size(o));
        return o[0];
    }

    /**
     * Return the power spectrum of an apodised cap mask for degrees 0 through top.
     *
     * @param radius the cap radius in radians
     * @param width the edge width in radians
     * @param top the top degree, at most 2046
     * @return top + 1 values
     * @throws ShtException when the library rejects an input
     */
    public static double[] apodisedCapSpectrum(double radius, double width, int top) {
        bounded(top, "top", 2046);
        double[] work = new double[items(apodisedCapWorkLen(top), "work")];
        double[] o = new double[top + 1];
        Native.call("apodised_cap_spectrum", radius, width, (long) top, Native.out(work, 1), Native.out(o, 1));
        return o;
    }

    /**
     * Return the number of complex work items of the vector functions. This form uses float.
     *
     * @param top the top degree
     * @param nSide the pixel side count
     * @return the number of complex work items
     * @throws ShtException when the library rejects an input
     */
    public static long vectorWorkLenF32(int top, int nSide) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        long[] o = new long[1];
        Native.call("vector_work_len_f32", (long) top, (long) nSide, Native.size(o));
        return o[0];
    }

    /**
     * Return the north and east parts of a wind map from gradient and curl coefficients. This form uses float.
     *
     * @param gradient the gradient coefficients, interleaved real and imaginary
     * @param curl the curl coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @param nSide the pixel side count
     * @return the north and east parts
     * @throws ShtException when the library rejects an input
     */
    public static Wind32 vectorSynthesis(float[] gradient, float[] curl, int top, float radius, int nSide) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        float[] work = new float[2 * items(vectorWorkLenF32(top, nSide), "work")];
        float[] scratch = new float[items(spinScratchLen(top), "scratch")];
        int n = pixels(nSide);
        float[] north = new float[n];
        float[] east = new float[n];
        Native.call("vector_synthesis_f32", Native.in(gradient, 2), Native.in(curl, 2), (long) top, radius, (long) nSide,
            Native.out(north, 1), Native.out(east, 1), Native.out(work, 2), Native.out(scratch, 1));
        return new Wind32(north, east);
    }

    /**
     * Return the north and east parts of the gradient of a scalar field. This form uses float.
     *
     * @param coefficients the scalar coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @param nSide the pixel side count
     * @return the north and east parts
     * @throws ShtException when the library rejects an input
     */
    public static Wind32 gradientField(float[] coefficients, int top, float radius, int nSide) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        float[] work = new float[2 * items(vectorWorkLenF32(top, nSide), "work")];
        float[] scratch = new float[items(spinScratchLen(top), "scratch")];
        int n = pixels(nSide);
        float[] north = new float[n];
        float[] east = new float[n];
        Native.call("gradient_field_f32", Native.in(coefficients, 2), (long) top, radius, (long) nSide,
            Native.out(north, 1), Native.out(east, 1), Native.out(work, 2), Native.out(scratch, 1));
        return new Wind32(north, east);
    }

    /**
     * Return the gradient and curl coefficients of a wind map. This form uses float.
     *
     * @param north the north part of the wind map
     * @param east the east part of the wind map
     * @param nSide the pixel side count
     * @param top the top degree
     * @param radius the sphere radius
     * @param iterations the refinement count; 0 is the plain call
     * @return the gradient and curl coefficients
     * @throws ShtException when the library rejects an input
     */
    public static VectorCoefficients32 vectorAnalysis(float[] north, float[] east, int nSide, int top, float radius, int iterations) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        float[] work = new float[2 * items(vectorWorkLenF32(top, nSide), "work")];
        float[] scratch = new float[items(spinScratchLen(top), "scratch")];
        int n = 2 * triangle(top);
        float[] gradient = new float[n];
        float[] curl = new float[n];
        Native.call("vector_analysis_f32", Native.in(north, 1), Native.in(east, 1), (long) nSide, (long) top, radius, (long) iterations,
            Native.out(gradient, 2), Native.out(curl, 2), Native.out(work, 2), Native.out(scratch, 1));
        return new VectorCoefficients32(gradient, curl);
    }

    /**
     * Return the coefficients of the divergence of a wind map. This form uses float.
     *
     * @param north the north part of the wind map
     * @param east the east part of the wind map
     * @param nSide the pixel side count
     * @param top the top degree
     * @param radius the sphere radius
     * @param iterations the refinement count; 0 is the plain call
     * @return the coefficients of the divergence
     * @throws ShtException when the library rejects an input
     */
    public static float[] divergence(float[] north, float[] east, int nSide, int top, float radius, int iterations) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        float[] work = new float[2 * items(vectorWorkLenF32(top, nSide), "work")];
        float[] scratch = new float[items(spinScratchLen(top), "scratch")];
        float[] o = new float[2 * triangle(top)];
        Native.call("divergence_f32", Native.in(north, 1), Native.in(east, 1), (long) nSide, (long) top, radius, (long) iterations,
            Native.out(o, 2), Native.out(work, 2), Native.out(scratch, 1));
        return o;
    }

    /**
     * Return the coefficients of the vertical curl of a wind map. This form uses float.
     *
     * @param north the north part of the wind map
     * @param east the east part of the wind map
     * @param nSide the pixel side count
     * @param top the top degree
     * @param radius the sphere radius
     * @param iterations the refinement count; 0 is the plain call
     * @return the coefficients of the vertical curl
     * @throws ShtException when the library rejects an input
     */
    public static float[] verticalCurl(float[] north, float[] east, int nSide, int top, float radius, int iterations) {
        bounded(top, "top", MAX_SPIN);
        bounded(nSide, "n_side", MAX_SPIN);
        float[] work = new float[2 * items(vectorWorkLenF32(top, nSide), "work")];
        float[] scratch = new float[items(spinScratchLen(top), "scratch")];
        float[] o = new float[2 * triangle(top)];
        Native.call("vertical_curl_f32", Native.in(north, 1), Native.in(east, 1), (long) nSide, (long) top, radius, (long) iterations,
            Native.out(o, 2), Native.out(work, 2), Native.out(scratch, 1));
        return o;
    }

    /**
     * Return the Laplacian. This form uses float.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @return the new coefficients
     * @throws ShtException when the library rejects an input
     */
    public static float[] laplacian(float[] coefficients, int top, float radius) {
        bounded(top, "top", MAX_SPIN);
        float[] c = coefficients.clone();
        Native.call("laplacian_f32", Native.out(c, 2), (long) top, radius);
        return c;
    }

    /**
     * Return the Laplacian and its exact variances. This form uses float.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param stdDev one standard deviation for all values, or one for each value
     * @param top the top degree
     * @param radius the sphere radius
     * @return the coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 laplacianU(float[] coefficients, float[] stdDev, int top, float radius) {
        bounded(top, "top", MAX_SPIN);
        float[] c = coefficients.clone();
        float[] u = new float[3 * (c.length / 2)];
        Native.call("laplacian_u_f32", Native.out(c, 2), Native.in(stdDev, 1), (long) top, radius, Native.out(u, 3));
        return new Uncertain32(c, u);
    }

    /**
     * Return the inverse Laplacian, with degree 0 set to zero. This form uses float.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @return the new coefficients
     * @throws ShtException when the library rejects an input
     */
    public static float[] inverseLaplacian(float[] coefficients, int top, float radius) {
        bounded(top, "top", MAX_SPIN);
        float[] c = coefficients.clone();
        Native.call("inverse_laplacian_f32", Native.out(c, 2), (long) top, radius);
        return c;
    }

    /**
     * Return the inverse Laplacian, with degree 0 set to zero and its exact variances. This form uses float.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param stdDev one standard deviation for all values, or one for each value
     * @param top the top degree
     * @param radius the sphere radius
     * @return the coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 inverseLaplacianU(float[] coefficients, float[] stdDev, int top, float radius) {
        bounded(top, "top", MAX_SPIN);
        float[] c = coefficients.clone();
        float[] u = new float[3 * (c.length / 2)];
        Native.call("inverse_laplacian_u_f32", Native.out(c, 2), Native.in(stdDev, 1), (long) top, radius, Native.out(u, 3));
        return new Uncertain32(c, u);
    }

    /**
     * Return the field smoothed by a Gaussian. This form uses float.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param top the top degree
     * @param radius the sphere radius
     * @param sigma the Gaussian width in radians
     * @return the new coefficients
     * @throws ShtException when the library rejects an input
     */
    public static float[] gaussianSmooth(float[] coefficients, int top, float radius, float sigma) {
        bounded(top, "top", MAX_SPIN);
        float[] c = coefficients.clone();
        Native.call("gaussian_smooth_f32", Native.out(c, 2), (long) top, radius, sigma);
        return c;
    }

    /**
     * Return the field smoothed by a Gaussian and its exact variances. This form uses float.
     *
     * @param coefficients the coefficients, interleaved real and imaginary
     * @param stdDev one standard deviation for all values, or one for each value
     * @param top the top degree
     * @param radius the sphere radius
     * @param sigma the Gaussian width in radians
     * @return the coefficients and their variance triples
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 gaussianSmoothU(float[] coefficients, float[] stdDev, int top, float radius, float sigma) {
        bounded(top, "top", MAX_SPIN);
        float[] c = coefficients.clone();
        float[] u = new float[3 * (c.length / 2)];
        Native.call("gaussian_smooth_u_f32", Native.out(c, 2), Native.in(stdDev, 1), (long) top, radius, sigma, Native.out(u, 3));
        return new Uncertain32(c, u);
    }

    /**
     * Return one Wigner 3j symbol. A forbidden combination gives 0. This form uses float.
     *
     * @param j1 a degree
     * @param j2 a degree
     * @param j3 a degree
     * @param m1 an order
     * @param m2 an order
     * @param m3 an order
     * @return the symbol
     * @throws ShtException when the library rejects an input
     */
    public static float wigner3jF32(int j1, int j2, int j3, int m1, int m2, int m3) {
        float[] o = new float[1];
        Native.call("wigner_3j_f32", (long) j1, (long) j2, (long) j3, (long) m1, (long) m2, (long) m3, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return the smallest third degree and the number of third degrees of a family. This form uses float.
     *
     * @param j1 a degree
     * @param j2 a degree
     * @param m1 an order
     * @param m2 an order
     * @return the smallest j3 and the count
     * @throws ShtException when the library rejects an input
     */
    public static int[] wigner3jRangeF32(int j1, int j2, int m1, int m2) {
        long[] o = new long[2];
        Native.call("wigner_3j_range_f32", (long) j1, (long) j2, (long) m1, (long) m2, Native.size(o));
        return new int[] {(int) o[0], (int) o[1]};
    }

    /**
     * Return the symbols of every third degree, with the smallest one. This form uses float.
     *
     * @param j1 a degree
     * @param j2 a degree
     * @param m1 an order
     * @param m2 an order
     * @return the smallest j3 and the symbols
     * @throws ShtException when the library rejects an input
     */
    public static Wigner3jFamily32 wigner3jAllF32(int j1, int j2, int m1, int m2) {
        int count = wigner3jRangeF32(j1, j2, m1, m2)[1];
        float[] o = new float[count];
        long[] first = new long[1];
        Native.call("wigner_3j_all_f32", (long) j1, (long) j2, (long) m1, (long) m2, Native.out(o, 1), Native.size(first));
        return new Wigner3jFamily32((int) first[0], o);
    }

    /**
     * Return one Clebsch-Gordan coefficient. This form uses float.
     *
     * @param j1 a degree
     * @param m1 an order
     * @param j2 a degree
     * @param m2 an order
     * @param j a degree
     * @param m an order
     * @return the coefficient
     * @throws ShtException when the library rejects an input
     */
    public static float clebschGordanF32(int j1, int m1, int j2, int m2, int j, int m) {
        float[] o = new float[1];
        Native.call("clebsch_gordan_f32", (long) j1, (long) m1, (long) j2, (long) m2, (long) j, (long) m, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return the integral of three spherical harmonics. This form uses float.
     *
     * @param l1 a degree
     * @param l2 a degree
     * @param l3 a degree
     * @param m1 an order
     * @param m2 an order
     * @param m3 an order
     * @return the coefficient
     * @throws ShtException when the library rejects an input
     */
    public static float gauntF32(int l1, int l2, int l3, int m1, int m2, int m3) {
        float[] o = new float[1];
        Native.call("gaunt_f32", (long) l1, (long) l2, (long) l3, (long) m1, (long) m2, (long) m3, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return the coupling matrix of a mask spectrum, row by row. This form uses float.
     *
     * @param w the mask power spectrum
     * @param top the top degree, at most 1023
     * @return the (top + 1) squared matrix values
     * @throws ShtException when the library rejects an input
     */
    public static float[] maskCoupling(float[] w, int top) {
        bounded(top, "top", 1023);
        float[] o = new float[(top + 1) * (top + 1)];
        Native.call("mask_coupling_f32", Native.in(w, 1), (long) top, Native.out(o, 1));
        return o;
    }

    /**
     * Return the coupling matrix averaged over the degree bins. This form uses float.
     *
     * @param m the coupling matrix
     * @param top the top degree
     * @param edges the ascending bin edges
     * @return one row and column for each bin
     * @throws ShtException when the library rejects an input
     */
    public static float[] binMatrix(float[] m, int top, int[] edges) {
        bounded(top, "top", 1023);
        long[] e = edges(edges);
        int n = Math.max(e.length - 1, 0);
        float[] o = new float[n * n];
        Native.call("bin_matrix_f32", Native.in(m, 1), (long) top, new Native.Slice(e, 1, false), Native.out(o, 1));
        return o;
    }

    /**
     * Return the mean of a spectrum in each degree bin. This form uses float.
     *
     * @param c the spectrum
     * @param edges the ascending bin edges
     * @return one value for each bin
     * @throws ShtException when the library rejects an input
     */
    public static float[] binSpectrum(float[] c, int[] edges) {
        long[] e = edges(edges);
        float[] o = new float[Math.max(e.length - 1, 0)];
        Native.call("bin_spectrum_f32", Native.in(c, 1), new Native.Slice(e, 1, false), Native.out(o, 1));
        return o;
    }

    /**
     * Return the number of double work items of decouple. This form uses float.
     *
     * @param n the number of bins
     * @return the number of work items
     * @throws ShtException when the library rejects an input
     */
    public static long decoupleWorkLenF32(int n) {
        bounded(n, "n", 1023);
        long[] o = new long[1];
        Native.call("decouple_work_len_f32", (long) n, Native.size(o));
        return o[0];
    }

    /**
     * Return the sky spectrum from a binned coupling matrix and a measured spectrum. This form uses float.
     *
     * @param k the binned coupling matrix, n by n
     * @param n the number of bins
     * @param c the measured binned spectrum
     * @return the sky spectrum
     * @throws ShtException when the library rejects an input
     */
    public static float[] decouple(float[] k, int n, float[] c) {
        bounded(n, "n", 1023);
        double[] work = new double[2 * n * n];
        float[] o = new float[n];
        Native.call("decouple_f32", Native.in(k, 1), (long) n, Native.in(c, 1), Native.out(work, 1), Native.out(o, 1));
        return o;
    }

    /**
     * Return the sky spectrum and its exact standard deviation. This form uses float.
     *
     * @param k the binned coupling matrix, n by n
     * @param n the number of bins
     * @param c the measured binned spectrum
     * @param stdDev the standard deviation of the measured spectrum
     * @return the spectrum and its standard deviation
     * @throws ShtException when the library rejects an input
     */
    public static Uncertain32 decoupleU(float[] k, int n, float[] c, float[] stdDev) {
        bounded(n, "n", 1023);
        double[] work = new double[2 * n * n];
        float[] o = new float[n];
        float[] u = new float[n];
        Native.call("decouple_u_f32", Native.in(k, 1), (long) n, Native.in(c, 1), Native.in(stdDev, 1), Native.out(work, 1),
            Native.out(o, 1), Native.out(u, 1));
        return new Uncertain32(o, u);
    }

    /**
     * Return the apodised cap mask at one colatitude. This form uses float.
     *
     * @param theta the colatitude in radians
     * @param radius the cap radius in radians
     * @param width the edge width in radians
     * @return the mask value
     * @throws ShtException when the library rejects an input
     */
    public static float apodisedCap(float theta, float radius, float width) {
        float[] o = new float[1];
        Native.call("apodised_cap_f32", theta, radius, width, Native.out(o, 1));
        return o[0];
    }

    /**
     * Return the number of double work items of apodisedCapSpectrum. This form uses float.
     *
     * @param top the top degree
     * @return the number of work items
     * @throws ShtException when the library rejects an input
     */
    public static long apodisedCapWorkLenF32(int top) {
        bounded(top, "top", 2046);
        long[] o = new long[1];
        Native.call("apodised_cap_work_len_f32", (long) top, Native.size(o));
        return o[0];
    }

    /**
     * Return the power spectrum of an apodised cap mask for degrees 0 through top. This form uses float.
     *
     * @param radius the cap radius in radians
     * @param width the edge width in radians
     * @param top the top degree, at most 2046
     * @return top + 1 values
     * @throws ShtException when the library rejects an input
     */
    public static float[] apodisedCapSpectrum(float radius, float width, int top) {
        bounded(top, "top", 2046);
        double[] work = new double[items(apodisedCapWorkLenF32(top), "work")];
        float[] o = new float[top + 1];
        Native.call("apodised_cap_spectrum_f32", radius, width, (long) top, Native.out(work, 1), Native.out(o, 1));
        return o;
    }
}
