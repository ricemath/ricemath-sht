// Made from the template of the repository tooling: one method for each function, in double and float.
#nullable enable
using System;

namespace RiceMath.Sht;

public static unsafe partial class Sht
{
    /// <summary>Return the Gauss-Legendre ring cosines and weights for <paramref name="count"/> rings.</summary>
    public static Rings GaussLegendreRings(int count)
    {
        Bounded(count, "count", MaxRings);
        var cosines = new double[count];
        var weights = new double[count];
        Native.Detail d = default;
        fixed (double* pc = cosines, pw = weights)
        {
            var a = new Native.GaussLegendreRingsArgs { cosines = Out(pc, count), weights = Out(pw, count) };
            Check(Native.GaussLegendreRings(a, &d), &d);
        }

        return new Rings(cosines, weights);
    }

    /// <summary>Return the normalised Legendre values of order <paramref name="m"/> for <paramref name="count"/> degrees.</summary>
    public static double[] LegendreColumn(int m, double cosine, int count)
    {
        Bounded(m, "m", MaxDegree);
        Bounded(count, "count", MaxDegree + 1L);
        var o = new double[count];
        Native.Detail d = default;
        fixed (double* po = o)
        {
            var a = new Native.LegendreColumnArgs { m = U(m), cosine = cosine, @out = Out(po, count) };
            Check(Native.LegendreColumn(a, &d), &d);
        }

        return o;
    }

    /// <summary>Return one normalised Legendre value.</summary>
    public static double LegendreValue(int m, int degree, double x)
    {
        Bounded(m, "m", MaxDegree);
        Bounded(degree, "degree", MaxDegree);
        double o = 0;
        Native.Detail d = default;
        var a = new Native.LegendreValueArgs { m = U(m), degree = U(degree), x = x, @out = Out(&o, 1) };
        Check(Native.LegendreValue(a, &d), &d);
        return o;
    }

    /// <summary>Return the ring cosines and weights of a ring family.</summary>
    public static Rings RingWeights(Grid rings)
    {
        Bounded(rings.Count, "count", MaxRings);
        var cosines = new double[rings.Count];
        var weights = new double[rings.Count];
        Native.Detail d = default;
        fixed (double* pc = cosines, pw = weights)
        {
            var a = new Native.RingWeightsArgs { rings = ToNative(rings), cosines = Out(pc, cosines.Length), weights = Out(pw, weights.Length) };
            Check(Native.RingWeights(a, &d), &d);
        }

        return new Rings(cosines, weights);
    }

    /// <summary>Return the index of a coefficient in order-first triangular storage.</summary>
    public static long CoefficientIndex(int top, int l, int m)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.CoefficientIndexArgs { top = U(top), l = U(l), m = U(m), @out = Out(&o, 1) };
        Check(Native.CoefficientIndex(a, &d), &d);
        return (long)o;
    }

    /// <summary>Return the scratch length, in numbers, that a grid transform needs.</summary>
    public static long GridScratchLen(Grid grid, int top)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.GridScratchLenArgs { grid = ToNative(grid), top = U(top), @out = Out(&o, 1) };
        Check(Native.GridScratchLen(a, &d), &d);
        return (long)o;
    }

    /// <summary>Return the map value at one longitude and cosine.</summary>
    public static double SynthesisAt(ReadOnlySpan<double> coefficients, int top, double longitude, double cosine)
    {
        double o = 0;
        Native.Detail d = default;
        fixed (double* pc = coefficients)
        {
            var a = new Native.SynthesisAtArgs { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), top = U(top), longitude = longitude, cosine = cosine, @out = Out(&o, 1) };
            Check(Native.SynthesisAt(a, &d), &d);
        }

        return o;
    }

    /// <summary>Synthesise a map on a grid from coefficients.</summary>
    public static double[] Synthesis(ReadOnlySpan<double> coefficients, int top, Grid grid)
    {
        var map = new double[MapLength(grid)];
        var scratch = new double[Items(GridScratchLen(grid, top), "scratch")];
        Native.Detail d = default;
        fixed (double* pc = coefficients, pm = map, ps = scratch)
        {
            var a = new Native.SynthesisArgs { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), top = U(top), grid = ToNative(grid), map = Out(pm, map.Length), scratch = Out(ps, scratch.Length) };
            Check(Native.Synthesis(a, &d), &d);
        }

        return map;
    }

    /// <summary>Analyse a map on a grid into coefficients.</summary>
    public static double[] Analysis(ReadOnlySpan<double> map, Grid grid, int top)
    {
        var coefficients = new double[2 * Triangle(top)];
        var scratch = new double[Items(GridScratchLen(grid, top), "scratch")];
        Native.Detail d = default;
        fixed (double* pm = map, pc = coefficients, ps = scratch)
        {
            var a = new Native.AnalysisArgs { map = In(pm, map.Length), grid = ToNative(grid), top = U(top), coefficients = Out(pc, coefficients.Length / 2), scratch = Out(ps, scratch.Length) };
            Check(Native.Analysis(a, &d), &d);
        }

        return coefficients;
    }

    /// <summary>Synthesise a map and its uncertainty.</summary>
    public static Uncertain SynthesisU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, Grid grid)
    {
        var map = new double[MapLength(grid)];
        var uncertainty = new double[map.Length];
        var scratch = new double[Items(GridScratchLen(grid, top), "scratch")];
        Native.Detail d = default;
        fixed (double* pc = coefficients, psd = stdDev, pm = map, pu = uncertainty, ps = scratch)
        {
            var a = new Native.SynthesisUArgs { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), std_dev = In(psd, stdDev.Length), top = U(top), grid = ToNative(grid), map = Out(pm, map.Length), uncertainty = Out(pu, uncertainty.Length), scratch = Out(ps, scratch.Length) };
            Check(Native.SynthesisU(a, &d), &d);
        }

        return new Uncertain(map, uncertainty);
    }

    /// <summary>Analyse a map and carry its standard deviations to the coefficients.</summary>
    public static Uncertain AnalysisU(ReadOnlySpan<double> map, ReadOnlySpan<double> stdDev, Grid grid, int top)
    {
        int n = Triangle(top);
        var coefficients = new double[2 * n];
        var variance = new double[3 * n];
        var scratch = new double[Items(GridScratchLen(grid, top), "scratch")];
        Native.Detail d = default;
        fixed (double* pm = map, psd = stdDev, pc = coefficients, pv = variance, ps = scratch)
        {
            var a = new Native.AnalysisUArgs { map = In(pm, map.Length), std_dev = In(psd, stdDev.Length), grid = ToNative(grid), top = U(top), coefficients = Out(pc, n), variance = Out(pv, n), scratch = Out(ps, scratch.Length) };
            Check(Native.AnalysisU(a, &d), &d);
        }

        return new Uncertain(coefficients, variance);
    }

    /// <summary>Return the Wigner small-d matrix of degree <paramref name="l"/>.</summary>
    public static double[] WignerD(int l, double beta)
    {
        Bounded(l, "l", MaxRotate);
        var o = new double[(2 * l + 1) * (2 * l + 1)];
        Native.Detail d = default;
        fixed (double* po = o)
        {
            var a = new Native.WignerDArgs { l = U(l), beta = beta, @out = Out(po, o.Length) };
            Check(Native.WignerD(a, &d), &d);
        }

        return o;
    }

    /// <summary>Rotate coefficients by three Euler angles and return the rotated copy.</summary>
    public static double[] Rotate(ReadOnlySpan<double> coefficients, int top, double alpha, double beta, double gamma)
    {
        Bounded(top, "top", MaxRotate);
        var c = coefficients.ToArray();
        var scratch = new double[((2 * top + 1) * (2 * top + 1)) + (2 * (top + 1))];
        Native.Detail d = default;
        fixed (double* pc = c, ps = scratch)
        {
            var a = new Native.RotateArgs { coefficients = Out(pc, Pairs(c.Length, "coefficients")), top = U(top), alpha = alpha, beta = beta, gamma = gamma, scratch = Out(ps, scratch.Length) };
            Check(Native.Rotate(a, &d), &d);
        }

        return c;
    }

    /// <summary>Rotate coefficients and carry their standard deviations.</summary>
    public static Uncertain RotateU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, double alpha, double beta, double gamma)
    {
        Bounded(top, "top", MaxRotate);
        var c = coefficients.ToArray();
        var variance = new double[3 * (c.Length / 2)];
        var scratch = new double[((2 * top + 1) * (2 * top + 1)) + (2 * (top + 1))];
        Native.Detail d = default;
        fixed (double* pc = c, psd = stdDev, pv = variance, ps = scratch)
        {
            var a = new Native.RotateUArgs { coefficients = Out(pc, Pairs(c.Length, "coefficients")), std_dev = In(psd, stdDev.Length), top = U(top), alpha = alpha, beta = beta, gamma = gamma, uncertainty = Out(pv, variance.Length / 3), scratch = Out(ps, scratch.Length) };
            Check(Native.RotateU(a, &d), &d);
        }

        return new Uncertain(c, variance);
    }

    /// <summary>Return the power at each degree.</summary>
    public static double[] PowerSpectrum(ReadOnlySpan<double> coefficients, int top)
    {
        Bounded(top, "top", MaxDegree);
        var o = new double[top + 1];
        Native.Detail d = default;
        fixed (double* pc = coefficients, po = o)
        {
            var a = new Native.PowerSpectrumArgs { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), top = U(top), @out = Out(po, o.Length) };
            Check(Native.PowerSpectrum(a, &d), &d);
        }

        return o;
    }

    /// <summary>Return the power at each degree with its uncertainty and noise bias.</summary>
    public static PowerSpectrum PowerSpectrumU(ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top)
    {
        Bounded(top, "top", MaxDegree);
        var o = new double[top + 1];
        var u = new double[top + 1];
        var b = new double[top + 1];
        Native.Detail d = default;
        fixed (double* pc = coefficients, psd = stdDev, po = o, pu = u, pb = b)
        {
            var a = new Native.PowerSpectrumUArgs { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), std_dev = In(psd, stdDev.Length), top = U(top), @out = Out(po, o.Length), uncertainty = Out(pu, u.Length), noise_bias = Out(pb, b.Length) };
            Check(Native.PowerSpectrumU(a, &d), &d);
        }

        return new PowerSpectrum(o, u, b);
    }

    /// <summary>Return the spin-weighted values of order <paramref name="m"/> for degrees from zero.</summary>
    public static double[] SpinColumn(int spin, int m, double theta, int count)
    {
        Bounded(count, "count", MaxSpin + 1L);
        var o = new double[count];
        Native.Detail d = default;
        fixed (double* po = o)
        {
            var a = new Native.SpinColumnArgs { spin = spin, m = m, theta = theta, @out = Out(po, count) };
            Check(Native.SpinColumn(a, &d), &d);
        }

        return o;
    }

    /// <summary>Return one spin-weighted value.</summary>
    public static double SpinValue(int spin, int m, int degree, double theta)
    {
        Bounded(degree, "degree", MaxSpin);
        double o = 0;
        Native.Detail d = default;
        var a = new Native.SpinValueArgs { spin = spin, m = m, degree = U(degree), theta = theta, @out = Out(&o, 1) };
        Check(Native.SpinValue(a, &d), &d);
        return o;
    }

    /// <summary>Return the cosines, weights and longitude counts of the equal-area rings.</summary>
    public static double[] EqualAreaRings(int nSide)
    {
        Bounded(nSide, "n_side", MaxSpin);
        var o = new double[3 * ((4 * nSide) - 1)];
        Native.Detail d = default;
        fixed (double* po = o)
        {
            var a = new Native.EqualAreaRingsArgs { n_side = U(nSide), @out = Out(po, o.Length) };
            Check(Native.EqualAreaRings(a, &d), &d);
        }

        return o;
    }

    /// <summary>Return the scratch length, in numbers, that a spin transform needs.</summary>
    public static long SpinScratchLen(int top)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.SpinScratchLenArgs { top = U(top), @out = Out(&o, 1) };
        Check(Native.SpinScratchLen(a, &d), &d);
        return (long)o;
    }

    /// <summary>Return the number of equal-area pixels.</summary>
    public static long EqualAreaPixels(int nSide)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.EqualAreaPixelsArgs { n_side = U(nSide), @out = Out(&o, 1) };
        Check(Native.EqualAreaPixels(a, &d), &d);
        return (long)o;
    }

    /// <summary>Return the index of a spin coefficient with a signed order.</summary>
    public static long SpinCoefficientIndex(int top, int l, int m)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.SpinCoefficientIndexArgs { top = U(top), l = U(l), m = m, @out = Out(&o, 1) };
        Check(Native.SpinCoefficientIndex(a, &d), &d);
        return (long)o;
    }

    /// <summary>Synthesise a spin-weighted map on the equal-area pixels.</summary>
    public static double[] SpinSynthesis(int spin, ReadOnlySpan<double> coefficients, int top, int nSide)
    {
        var map = new double[2 * Pixels(nSide)];
        var scratch = new double[Items(SpinScratchLen(top), "scratch")];
        Native.Detail d = default;
        fixed (double* pc = coefficients, pm = map, ps = scratch)
        {
            var a = new Native.SpinSynthesisArgs { spin = spin, coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), top = U(top), n_side = U(nSide), map = Out(pm, map.Length / 2), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinSynthesis(a, &d), &d);
        }

        return map;
    }

    /// <summary>Analyse a spin-weighted map into coefficients.</summary>
    public static double[] SpinAnalysis(int spin, ReadOnlySpan<double> map, int nSide, int top)
    {
        var c = new double[2 * Square(top)];
        var scratch = new double[Items(SpinScratchLen(top), "scratch")];
        Native.Detail d = default;
        fixed (double* pm = map, pc = c, ps = scratch)
        {
            var a = new Native.SpinAnalysisArgs { spin = spin, map = In(pm, Pairs(map.Length, "map")), n_side = U(nSide), top = U(top), coefficients = Out(pc, c.Length / 2), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinAnalysis(a, &d), &d);
        }

        return c;
    }

    /// <summary>Analyse a spin-weighted map with iterative refinement.</summary>
    public static double[] SpinAnalysisRefined(int spin, ReadOnlySpan<double> map, int nSide, int top, int iterations)
    {
        Bounded(iterations, "iterations", int.MaxValue);
        var c = new double[2 * Square(top)];
        var residual = new double[map.Length];
        var delta = new double[c.Length];
        var scratch = new double[Items(SpinScratchLen(top), "scratch")];
        Native.Detail d = default;
        fixed (double* pm = map, pc = c, pr = residual, pd = delta, ps = scratch)
        {
            var a = new Native.SpinAnalysisRefinedArgs { spin = spin, map = In(pm, Pairs(map.Length, "map")), n_side = U(nSide), top = U(top), iterations = U(iterations), coefficients = Out(pc, c.Length / 2), residual = Out(pr, residual.Length / 2), delta = Out(pd, delta.Length / 2), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinAnalysisRefined(a, &d), &d);
        }

        return c;
    }

    /// <summary>Synthesise a spin-weighted map and its variance.</summary>
    public static Uncertain SpinSynthesisU(int spin, ReadOnlySpan<double> coefficients, ReadOnlySpan<double> stdDev, int top, int nSide)
    {
        int n = Pixels(nSide);
        var map = new double[2 * n];
        var variance = new double[3 * n];
        var scratch = new double[Items(SpinScratchLen(top), "scratch")];
        Native.Detail d = default;
        fixed (double* pc = coefficients, psd = stdDev, pm = map, pv = variance, ps = scratch)
        {
            var a = new Native.SpinSynthesisUArgs { spin = spin, coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), std_dev = In(psd, stdDev.Length), top = U(top), n_side = U(nSide), map = Out(pm, n), variance = Out(pv, n), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinSynthesisU(a, &d), &d);
        }

        return new Uncertain(map, variance);
    }

    /// <summary>Analyse a spin-weighted map and carry its standard deviations.</summary>
    public static Uncertain SpinAnalysisU(int spin, ReadOnlySpan<double> map, ReadOnlySpan<double> stdDev, int nSide, int top)
    {
        int n = Square(top);
        var c = new double[2 * n];
        var variance = new double[3 * n];
        var scratch = new double[Items(SpinScratchLen(top), "scratch")];
        Native.Detail d = default;
        fixed (double* pm = map, psd = stdDev, pc = c, pv = variance, ps = scratch)
        {
            var a = new Native.SpinAnalysisUArgs { spin = spin, map = In(pm, Pairs(map.Length, "map")), std_dev = In(psd, stdDev.Length), n_side = U(nSide), top = U(top), coefficients = Out(pc, n), variance = Out(pv, n), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinAnalysisU(a, &d), &d);
        }

        return new Uncertain(c, variance);
    }

    /// <summary>Return the amplitude and phase of a complex value with its variance.</summary>
    public static PolarResult Polar(double re, double im, ReadOnlySpan<double> variance)
    {
        if (variance.Length != 3)
        {
            throw new ShtException(ErrorKind.Length, "variance", "must have three values");
        }

        double* o = stackalloc double[4];
        Native.Detail d = default;
        var a = new Native.PolarArgs
        {
            value = new Native.Complex { re = re, im = im },
            variance = new Native.ComplexVariance { re = variance[0], im = variance[1], covariance = variance[2] },
            @out = Out(o, 1),
        };
        Check(Native.Polar(a, &d), &d);
        return new PolarResult(o[0], o[1], o[2], o[3]);
    }

    /// <summary>Return the Gauss-Legendre ring cosines and weights for <paramref name="count"/> rings.</summary>
    public static Rings32 GaussLegendreRingsF32(int count)
    {
        Bounded(count, "count", MaxRings);
        var cosines = new float[count];
        var weights = new float[count];
        Native.Detail d = default;
        fixed (float* pc = cosines, pw = weights)
        {
            var a = new Native.GaussLegendreRingsF32Args { cosines = Out(pc, count), weights = Out(pw, count) };
            Check(Native.GaussLegendreRingsF32(a, &d), &d);
        }

        return new Rings32(cosines, weights);
    }

    /// <summary>Return the normalised Legendre values of order <paramref name="m"/> for <paramref name="count"/> degrees.</summary>
    public static float[] LegendreColumn(int m, float cosine, int count)
    {
        Bounded(m, "m", MaxDegree);
        Bounded(count, "count", MaxDegree + 1L);
        var o = new float[count];
        Native.Detail d = default;
        fixed (float* po = o)
        {
            var a = new Native.LegendreColumnF32Args { m = U(m), cosine = cosine, @out = Out(po, count) };
            Check(Native.LegendreColumnF32(a, &d), &d);
        }

        return o;
    }

    /// <summary>Return one normalised Legendre value.</summary>
    public static float LegendreValue(int m, int degree, float x)
    {
        Bounded(m, "m", MaxDegree);
        Bounded(degree, "degree", MaxDegree);
        float o = 0;
        Native.Detail d = default;
        var a = new Native.LegendreValueF32Args { m = U(m), degree = U(degree), x = x, @out = Out(&o, 1) };
        Check(Native.LegendreValueF32(a, &d), &d);
        return o;
    }

    /// <summary>Return the ring cosines and weights of a ring family.</summary>
    public static Rings32 RingWeightsF32(Grid rings)
    {
        Bounded(rings.Count, "count", MaxRings);
        var cosines = new float[rings.Count];
        var weights = new float[rings.Count];
        Native.Detail d = default;
        fixed (float* pc = cosines, pw = weights)
        {
            var a = new Native.RingWeightsF32Args { rings = ToNative(rings), cosines = Out(pc, cosines.Length), weights = Out(pw, weights.Length) };
            Check(Native.RingWeightsF32(a, &d), &d);
        }

        return new Rings32(cosines, weights);
    }

    /// <summary>Return the index of a coefficient in order-first triangular storage.</summary>
    public static long CoefficientIndexF32(int top, int l, int m)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.CoefficientIndexF32Args { top = U(top), l = U(l), m = U(m), @out = Out(&o, 1) };
        Check(Native.CoefficientIndexF32(a, &d), &d);
        return (long)o;
    }

    /// <summary>Return the scratch length, in numbers, that a grid transform needs.</summary>
    public static long GridScratchLenF32(Grid grid, int top)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.GridScratchLenF32Args { grid = ToNative(grid), top = U(top), @out = Out(&o, 1) };
        Check(Native.GridScratchLenF32(a, &d), &d);
        return (long)o;
    }

    /// <summary>Return the map value at one longitude and cosine.</summary>
    public static float SynthesisAt(ReadOnlySpan<float> coefficients, int top, float longitude, float cosine)
    {
        float o = 0;
        Native.Detail d = default;
        fixed (float* pc = coefficients)
        {
            var a = new Native.SynthesisAtF32Args { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), top = U(top), longitude = longitude, cosine = cosine, @out = Out(&o, 1) };
            Check(Native.SynthesisAtF32(a, &d), &d);
        }

        return o;
    }

    /// <summary>Synthesise a map on a grid from coefficients.</summary>
    public static float[] Synthesis(ReadOnlySpan<float> coefficients, int top, Grid grid)
    {
        var map = new float[MapLength(grid)];
        var scratch = new float[Items(GridScratchLenF32(grid, top), "scratch")];
        Native.Detail d = default;
        fixed (float* pc = coefficients, pm = map, ps = scratch)
        {
            var a = new Native.SynthesisF32Args { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), top = U(top), grid = ToNative(grid), map = Out(pm, map.Length), scratch = Out(ps, scratch.Length) };
            Check(Native.SynthesisF32(a, &d), &d);
        }

        return map;
    }

    /// <summary>Analyse a map on a grid into coefficients.</summary>
    public static float[] Analysis(ReadOnlySpan<float> map, Grid grid, int top)
    {
        var coefficients = new float[2 * Triangle(top)];
        var scratch = new float[Items(GridScratchLenF32(grid, top), "scratch")];
        Native.Detail d = default;
        fixed (float* pm = map, pc = coefficients, ps = scratch)
        {
            var a = new Native.AnalysisF32Args { map = In(pm, map.Length), grid = ToNative(grid), top = U(top), coefficients = Out(pc, coefficients.Length / 2), scratch = Out(ps, scratch.Length) };
            Check(Native.AnalysisF32(a, &d), &d);
        }

        return coefficients;
    }

    /// <summary>Synthesise a map and its uncertainty.</summary>
    public static Uncertain32 SynthesisU(ReadOnlySpan<float> coefficients, ReadOnlySpan<float> stdDev, int top, Grid grid)
    {
        var map = new float[MapLength(grid)];
        var uncertainty = new float[map.Length];
        var scratch = new float[Items(GridScratchLenF32(grid, top), "scratch")];
        Native.Detail d = default;
        fixed (float* pc = coefficients, psd = stdDev, pm = map, pu = uncertainty, ps = scratch)
        {
            var a = new Native.SynthesisUF32Args { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), std_dev = In(psd, stdDev.Length), top = U(top), grid = ToNative(grid), map = Out(pm, map.Length), uncertainty = Out(pu, uncertainty.Length), scratch = Out(ps, scratch.Length) };
            Check(Native.SynthesisUF32(a, &d), &d);
        }

        return new Uncertain32(map, uncertainty);
    }

    /// <summary>Analyse a map and carry its standard deviations to the coefficients.</summary>
    public static Uncertain32 AnalysisU(ReadOnlySpan<float> map, ReadOnlySpan<float> stdDev, Grid grid, int top)
    {
        int n = Triangle(top);
        var coefficients = new float[2 * n];
        var variance = new float[3 * n];
        var scratch = new float[Items(GridScratchLenF32(grid, top), "scratch")];
        Native.Detail d = default;
        fixed (float* pm = map, psd = stdDev, pc = coefficients, pv = variance, ps = scratch)
        {
            var a = new Native.AnalysisUF32Args { map = In(pm, map.Length), std_dev = In(psd, stdDev.Length), grid = ToNative(grid), top = U(top), coefficients = Out(pc, n), variance = Out(pv, n), scratch = Out(ps, scratch.Length) };
            Check(Native.AnalysisUF32(a, &d), &d);
        }

        return new Uncertain32(coefficients, variance);
    }

    /// <summary>Return the Wigner small-d matrix of degree <paramref name="l"/>.</summary>
    public static float[] WignerD(int l, float beta)
    {
        Bounded(l, "l", MaxRotate);
        var o = new float[(2 * l + 1) * (2 * l + 1)];
        Native.Detail d = default;
        fixed (float* po = o)
        {
            var a = new Native.WignerDF32Args { l = U(l), beta = beta, @out = Out(po, o.Length) };
            Check(Native.WignerDF32(a, &d), &d);
        }

        return o;
    }

    /// <summary>Rotate coefficients by three Euler angles and return the rotated copy.</summary>
    public static float[] Rotate(ReadOnlySpan<float> coefficients, int top, float alpha, float beta, float gamma)
    {
        Bounded(top, "top", MaxRotate);
        var c = coefficients.ToArray();
        var scratch = new float[((2 * top + 1) * (2 * top + 1)) + (2 * (top + 1))];
        Native.Detail d = default;
        fixed (float* pc = c, ps = scratch)
        {
            var a = new Native.RotateF32Args { coefficients = Out(pc, Pairs(c.Length, "coefficients")), top = U(top), alpha = alpha, beta = beta, gamma = gamma, scratch = Out(ps, scratch.Length) };
            Check(Native.RotateF32(a, &d), &d);
        }

        return c;
    }

    /// <summary>Rotate coefficients and carry their standard deviations.</summary>
    public static Uncertain32 RotateU(ReadOnlySpan<float> coefficients, ReadOnlySpan<float> stdDev, int top, float alpha, float beta, float gamma)
    {
        Bounded(top, "top", MaxRotate);
        var c = coefficients.ToArray();
        var variance = new float[3 * (c.Length / 2)];
        var scratch = new float[((2 * top + 1) * (2 * top + 1)) + (2 * (top + 1))];
        Native.Detail d = default;
        fixed (float* pc = c, psd = stdDev, pv = variance, ps = scratch)
        {
            var a = new Native.RotateUF32Args { coefficients = Out(pc, Pairs(c.Length, "coefficients")), std_dev = In(psd, stdDev.Length), top = U(top), alpha = alpha, beta = beta, gamma = gamma, uncertainty = Out(pv, variance.Length / 3), scratch = Out(ps, scratch.Length) };
            Check(Native.RotateUF32(a, &d), &d);
        }

        return new Uncertain32(c, variance);
    }

    /// <summary>Return the power at each degree.</summary>
    public static float[] PowerSpectrum(ReadOnlySpan<float> coefficients, int top)
    {
        Bounded(top, "top", MaxDegree);
        var o = new float[top + 1];
        Native.Detail d = default;
        fixed (float* pc = coefficients, po = o)
        {
            var a = new Native.PowerSpectrumF32Args { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), top = U(top), @out = Out(po, o.Length) };
            Check(Native.PowerSpectrumF32(a, &d), &d);
        }

        return o;
    }

    /// <summary>Return the power at each degree with its uncertainty and noise bias.</summary>
    public static PowerSpectrum32 PowerSpectrumU(ReadOnlySpan<float> coefficients, ReadOnlySpan<float> stdDev, int top)
    {
        Bounded(top, "top", MaxDegree);
        var o = new float[top + 1];
        var u = new float[top + 1];
        var b = new float[top + 1];
        Native.Detail d = default;
        fixed (float* pc = coefficients, psd = stdDev, po = o, pu = u, pb = b)
        {
            var a = new Native.PowerSpectrumUF32Args { coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), std_dev = In(psd, stdDev.Length), top = U(top), @out = Out(po, o.Length), uncertainty = Out(pu, u.Length), noise_bias = Out(pb, b.Length) };
            Check(Native.PowerSpectrumUF32(a, &d), &d);
        }

        return new PowerSpectrum32(o, u, b);
    }

    /// <summary>Return the spin-weighted values of order <paramref name="m"/> for degrees from zero.</summary>
    public static float[] SpinColumn(int spin, int m, float theta, int count)
    {
        Bounded(count, "count", MaxSpin + 1L);
        var o = new float[count];
        Native.Detail d = default;
        fixed (float* po = o)
        {
            var a = new Native.SpinColumnF32Args { spin = spin, m = m, theta = theta, @out = Out(po, count) };
            Check(Native.SpinColumnF32(a, &d), &d);
        }

        return o;
    }

    /// <summary>Return one spin-weighted value.</summary>
    public static float SpinValue(int spin, int m, int degree, float theta)
    {
        Bounded(degree, "degree", MaxSpin);
        float o = 0;
        Native.Detail d = default;
        var a = new Native.SpinValueF32Args { spin = spin, m = m, degree = U(degree), theta = theta, @out = Out(&o, 1) };
        Check(Native.SpinValueF32(a, &d), &d);
        return o;
    }

    /// <summary>Return the cosines, weights and longitude counts of the equal-area rings.</summary>
    public static float[] EqualAreaRingsF32(int nSide)
    {
        Bounded(nSide, "n_side", MaxSpin);
        var o = new float[3 * ((4 * nSide) - 1)];
        Native.Detail d = default;
        fixed (float* po = o)
        {
            var a = new Native.EqualAreaRingsF32Args { n_side = U(nSide), @out = Out(po, o.Length) };
            Check(Native.EqualAreaRingsF32(a, &d), &d);
        }

        return o;
    }

    /// <summary>Return the scratch length, in numbers, that a spin transform needs.</summary>
    public static long SpinScratchLenF32(int top)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.SpinScratchLenF32Args { top = U(top), @out = Out(&o, 1) };
        Check(Native.SpinScratchLenF32(a, &d), &d);
        return (long)o;
    }

    /// <summary>Return the number of equal-area pixels.</summary>
    public static long EqualAreaPixelsF32(int nSide)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.EqualAreaPixelsF32Args { n_side = U(nSide), @out = Out(&o, 1) };
        Check(Native.EqualAreaPixelsF32(a, &d), &d);
        return (long)o;
    }

    /// <summary>Return the index of a spin coefficient with a signed order.</summary>
    public static long SpinCoefficientIndexF32(int top, int l, int m)
    {
        nuint o = 0;
        Native.Detail d = default;
        var a = new Native.SpinCoefficientIndexF32Args { top = U(top), l = U(l), m = m, @out = Out(&o, 1) };
        Check(Native.SpinCoefficientIndexF32(a, &d), &d);
        return (long)o;
    }

    /// <summary>Synthesise a spin-weighted map on the equal-area pixels.</summary>
    public static float[] SpinSynthesis(int spin, ReadOnlySpan<float> coefficients, int top, int nSide)
    {
        var map = new float[2 * Pixels(nSide)];
        var scratch = new float[Items(SpinScratchLenF32(top), "scratch")];
        Native.Detail d = default;
        fixed (float* pc = coefficients, pm = map, ps = scratch)
        {
            var a = new Native.SpinSynthesisF32Args { spin = spin, coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), top = U(top), n_side = U(nSide), map = Out(pm, map.Length / 2), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinSynthesisF32(a, &d), &d);
        }

        return map;
    }

    /// <summary>Analyse a spin-weighted map into coefficients.</summary>
    public static float[] SpinAnalysis(int spin, ReadOnlySpan<float> map, int nSide, int top)
    {
        var c = new float[2 * Square(top)];
        var scratch = new float[Items(SpinScratchLenF32(top), "scratch")];
        Native.Detail d = default;
        fixed (float* pm = map, pc = c, ps = scratch)
        {
            var a = new Native.SpinAnalysisF32Args { spin = spin, map = In(pm, Pairs(map.Length, "map")), n_side = U(nSide), top = U(top), coefficients = Out(pc, c.Length / 2), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinAnalysisF32(a, &d), &d);
        }

        return c;
    }

    /// <summary>Analyse a spin-weighted map with iterative refinement.</summary>
    public static float[] SpinAnalysisRefined(int spin, ReadOnlySpan<float> map, int nSide, int top, int iterations)
    {
        Bounded(iterations, "iterations", int.MaxValue);
        var c = new float[2 * Square(top)];
        var residual = new float[map.Length];
        var delta = new float[c.Length];
        var scratch = new float[Items(SpinScratchLenF32(top), "scratch")];
        Native.Detail d = default;
        fixed (float* pm = map, pc = c, pr = residual, pd = delta, ps = scratch)
        {
            var a = new Native.SpinAnalysisRefinedF32Args { spin = spin, map = In(pm, Pairs(map.Length, "map")), n_side = U(nSide), top = U(top), iterations = U(iterations), coefficients = Out(pc, c.Length / 2), residual = Out(pr, residual.Length / 2), delta = Out(pd, delta.Length / 2), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinAnalysisRefinedF32(a, &d), &d);
        }

        return c;
    }

    /// <summary>Synthesise a spin-weighted map and its variance.</summary>
    public static Uncertain32 SpinSynthesisU(int spin, ReadOnlySpan<float> coefficients, ReadOnlySpan<float> stdDev, int top, int nSide)
    {
        int n = Pixels(nSide);
        var map = new float[2 * n];
        var variance = new float[3 * n];
        var scratch = new float[Items(SpinScratchLenF32(top), "scratch")];
        Native.Detail d = default;
        fixed (float* pc = coefficients, psd = stdDev, pm = map, pv = variance, ps = scratch)
        {
            var a = new Native.SpinSynthesisUF32Args { spin = spin, coefficients = In(pc, Pairs(coefficients.Length, "coefficients")), std_dev = In(psd, stdDev.Length), top = U(top), n_side = U(nSide), map = Out(pm, n), variance = Out(pv, n), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinSynthesisUF32(a, &d), &d);
        }

        return new Uncertain32(map, variance);
    }

    /// <summary>Analyse a spin-weighted map and carry its standard deviations.</summary>
    public static Uncertain32 SpinAnalysisU(int spin, ReadOnlySpan<float> map, ReadOnlySpan<float> stdDev, int nSide, int top)
    {
        int n = Square(top);
        var c = new float[2 * n];
        var variance = new float[3 * n];
        var scratch = new float[Items(SpinScratchLenF32(top), "scratch")];
        Native.Detail d = default;
        fixed (float* pm = map, psd = stdDev, pc = c, pv = variance, ps = scratch)
        {
            var a = new Native.SpinAnalysisUF32Args { spin = spin, map = In(pm, Pairs(map.Length, "map")), std_dev = In(psd, stdDev.Length), n_side = U(nSide), top = U(top), coefficients = Out(pc, n), variance = Out(pv, n), scratch = Out(ps, scratch.Length) };
            Check(Native.SpinAnalysisUF32(a, &d), &d);
        }

        return new Uncertain32(c, variance);
    }

    /// <summary>Return the amplitude and phase of a complex value with its variance.</summary>
    public static PolarResult32 Polar(float re, float im, ReadOnlySpan<float> variance)
    {
        if (variance.Length != 3)
        {
            throw new ShtException(ErrorKind.Length, "variance", "must have three values");
        }

        float* o = stackalloc float[4];
        Native.Detail d = default;
        var a = new Native.PolarF32Args
        {
            value = new Native.ComplexF32 { re = re, im = im },
            variance = new Native.ComplexVarianceF32 { re = variance[0], im = variance[1], covariance = variance[2] },
            @out = Out(o, 1),
        };
        Check(Native.PolarF32(a, &d), &d);
        return new PolarResult32(o[0], o[1], o[2], o[3]);
    }
}
