#nullable enable
using System;

namespace RiceMath.Sht;

/// <summary>The kind of an error that the C library reports.</summary>
public enum ErrorKind
{
    /// <summary>An argument has a value that is not allowed.</summary>
    Invalid,

    /// <summary>A buffer has the wrong length.</summary>
    Length,

    /// <summary>A size is too large.</summary>
    Overflow,

    /// <summary>A buffer is missing.</summary>
    NullBuffer,

    /// <summary>The library failed in a way that should not happen.</summary>
    Internal,
}

/// <summary>The error that a method throws when the C library rejects an input.</summary>
public sealed class ShtException : Exception
{
    /// <summary>Create the error from its kind and the fields of the C error detail.</summary>
    public ShtException(ErrorKind kind, string argument, string reason)
        : base($"{kind}: {argument}: {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the name of the argument that the library rejected.</summary>
    public string Argument { get; }

    /// <summary>Gets the reason that the library gives.</summary>
    public string Reason { get; }
}

/// <summary>The ring family of a grid.</summary>
public enum GridFamily
{
    /// <summary>Gauss-Legendre rings.</summary>
    GaussLegendre = 0,

    /// <summary>Clenshaw-Curtis rings.</summary>
    ClenshawCurtis = 1,

    /// <summary>Fejer rings.</summary>
    Fejer = 2,

    /// <summary>Driscoll-Healy rings.</summary>
    DriscollHealy = 3,
}

/// <summary>A grid: a ring family, the number of rings and the number of longitudes on each ring.</summary>
public readonly record struct Grid(GridFamily Family, int Count, int Longitudes);

/// <summary>Ring cosines and quadrature weights.</summary>
public readonly record struct Rings(double[] Cosines, double[] Weights);

/// <summary>Ring cosines and quadrature weights in single precision.</summary>
public readonly record struct Rings32(float[] Cosines, float[] Weights);

/// <summary>A value array and its uncertainty array.</summary>
public readonly record struct Uncertain(double[] Value, double[] Uncertainty);

/// <summary>A value array and its uncertainty array in single precision.</summary>
public readonly record struct Uncertain32(float[] Value, float[] Uncertainty);

/// <summary>The power at each degree, its uncertainty and its noise bias.</summary>
public readonly record struct PowerSpectrum(double[] Power, double[] Uncertainty, double[] NoiseBias);

/// <summary>The power at each degree, its uncertainty and its noise bias in single precision.</summary>
public readonly record struct PowerSpectrum32(float[] Power, float[] Uncertainty, float[] NoiseBias);

/// <summary>The amplitude and phase of a complex value, with their standard uncertainties.</summary>
public readonly record struct PolarResult(double Amplitude, double AmplitudeStdDev, double Phase, double PhaseStdDev);

/// <summary>The amplitude and phase of a complex value in single precision.</summary>
public readonly record struct PolarResult32(float Amplitude, float AmplitudeStdDev, float Phase, float PhaseStdDev);

/// <summary>The north and east parts of a wind map.</summary>
public readonly record struct Wind(double[] North, double[] East);

/// <summary>The north and east parts of a wind map, in single precision.</summary>
public readonly record struct Wind32(float[] North, float[] East);

/// <summary>The gradient and curl coefficients of a wind map.</summary>
public readonly record struct VectorCoefficients(double[] Gradient, double[] Curl);

/// <summary>The gradient and curl coefficients of a wind map, in single precision.</summary>
public readonly record struct VectorCoefficients32(float[] Gradient, float[] Curl);

/// <summary>The Wigner 3j symbols of a family and its smallest third degree.</summary>
public readonly record struct Wigner3jFamily(int First, double[] Values);

/// <summary>The Wigner 3j symbols of a family and its smallest third degree, in single precision.</summary>
public readonly record struct Wigner3jFamily32(int First, float[] Values);
