#nullable enable
using System;
using System.Runtime.InteropServices;

namespace RiceMath.Sht;

/// <summary>Spherical harmonic transforms over the ricemath-sht C library.</summary>
public static unsafe partial class Sht
{
    /// <summary>The largest top degree of a real transform.</summary>
    public const int MaxDegree = 16384;

    private const int MaxSpin = 4096;
    private const int MaxRotate = 1024;
    private const int MaxRings = 65535;
    private const long MaxItems = 1L << 28;

    /// <summary>Gets the file name of the C library that this platform expects.</summary>
    public static string LibraryFileName => Loader.FileName();

    private static void Bounded(long value, string name, long max)
    {
        if (value < 0 || value > max)
        {
            throw new ShtException(ErrorKind.Invalid, name, "out of range");
        }
    }

    private static int Items(long value, string name)
    {
        if (value > MaxItems)
        {
            throw new ShtException(ErrorKind.Overflow, name, "too large");
        }

        return (int)value;
    }

    private static int MapLength(Grid grid)
    {
        Bounded(grid.Count, "count", MaxRings);
        Bounded(grid.Longitudes, "longitudes", MaxRings);
        return Items((long)grid.Count * grid.Longitudes, "map");
    }

    private static int Triangle(int top)
    {
        Bounded(top, "top", MaxDegree);
        return Items((long)(top + 1) * (top + 2) / 2, "coefficients");
    }

    private static int Square(int top)
    {
        Bounded(top, "top", MaxSpin);
        return (top + 1) * (top + 1);
    }

    private static int Pixels(int nSide)
    {
        Bounded(nSide, "n_side", MaxSpin);
        return 12 * nSide * nSide;
    }

    private static int Pairs(int length, string name)
    {
        if ((length & 1) != 0)
        {
            throw new ShtException(ErrorKind.Length, name, "must hold pairs of numbers");
        }

        return length / 2;
    }

    private static nuint[] Edges(ReadOnlySpan<int> edges)
    {
        var result = new nuint[edges.Length];
        for (int i = 0; i < edges.Length; i++)
        {
            result[i] = U(edges[i]);
        }

        return result;
    }

    private static nuint U(int value)
    {
        if (value < 0)
        {
            throw new ShtException(ErrorKind.Invalid, "argument", "must not be negative");
        }

        return (nuint)value;
    }

    private static Native.Slice In(void* pointer, int length) =>
        new() { ptr = pointer, len = (nuint)length };

    private static Native.Slice Out(void* pointer, int length) =>
        new() { ptr = pointer, len = (nuint)length };

    private static Native.NativeGrid ToNative(Grid grid) =>
        new() { kind = (int)grid.Family, count = U(grid.Count), longitudes = U(grid.Longitudes) };

    private static void Check(int status, Native.Detail* detail)
    {
        if (status == 0)
        {
            return;
        }

        var kind = status switch
        {
            1 => ErrorKind.Invalid,
            2 => ErrorKind.Length,
            3 => ErrorKind.Overflow,
            4 => ErrorKind.NullBuffer,
            _ => ErrorKind.Internal,
        };
        string argument = Marshal.PtrToStringUTF8((nint)detail->argument, 32) ?? string.Empty;
        string reason = Marshal.PtrToStringUTF8((nint)detail->reason, 128) ?? string.Empty;
        throw new ShtException(kind, argument.TrimEnd('\0'), reason.TrimEnd('\0'));
    }
}
