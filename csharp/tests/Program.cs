#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using RiceMath.Sht;

namespace RiceMath.Sht.Tests;

/// <summary>Console tests: the exit code is not zero when a check fails. Run from the repository root.</summary>
public static class Program
{
    // The C library has no callback, so every function has a method and the list is empty.
    private static readonly HashSet<string> Exceptions = new();

    public static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "probe")
        {
            return Probe();
        }

        var tests = new (string Name, Action Run)[]
        {
            ("coverage", Coverage),
            ("replay", () => Replay(out _)),
            ("wigner and mask replay", WignerAndMask),
            ("single precision and round trip", PrecisionAndRoundTrip),
            ("errors", Errors),
            ("loader message", LoaderMessage),
            ("four threads", FourThreads),
        };
        int failed = 0;
        foreach (var (name, run) in tests)
        {
            try
            {
                run();
                Console.WriteLine("ok: " + name);
            }
            catch (Exception e)
            {
                failed++;
                Console.Error.WriteLine("FAIL: " + name + ": " + e.Message);
            }
        }

        return failed == 0 ? 0 : 1;
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_sht.h");
        string readme = File.ReadAllText("csharp/README.md");
        var methods = typeof(Sht).GetMethods(BindingFlags.Public | BindingFlags.Static);
        var missing = new List<string>();
        int count = 0;
        foreach (Match match in Regex.Matches(header, @"int32_t rm_sht_(\w+)\("))
        {
            count++;
            string name = match.Groups[1].Value;
            // C number forms are covered by the separate language task.
            if (name.EndsWith("_ratio", StringComparison.Ordinal) || name.EndsWith("_i64", StringComparison.Ordinal))
            {
                Check(readme.Contains("The forms of this language come with its own task.", StringComparison.Ordinal), "number-form reason");
                continue;
            }
            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string plain = Pascal(f32 ? name[..^4] : name);
            bool found = methods.Any(m => m.Name == plain && TakesFloat(m) == f32)
                || (f32 && methods.Any(m => m.Name == plain + "F32"));

            if (!found && !(Exceptions.Contains(name) && readme.Contains(name, StringComparison.Ordinal)))
            {
                missing.Add(name);
            }
            else if (!readme.Contains(plain, StringComparison.Ordinal))
            {
                missing.Add(name + " (not in csharp/README.md)");
            }
        }

        Check(count == 128, "the header lists 128 functions, found " + count);
        Check(missing.Count == 0, "no method or reason for: " + string.Join(", ", missing));
    }

    private static bool TakesFloat(MethodInfo m) =>
        m.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType == typeof(ReadOnlySpan<float>))
        || m.ReturnType.Name.EndsWith("32", StringComparison.Ordinal)
        || m.ReturnType == typeof(float) || m.ReturnType == typeof(float[]);

    private static double[] Numbers(string text) =>
        text.Split(',').Select(s => double.Parse(s, CultureInfo.InvariantCulture)).ToArray();

    private static double D(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static int I(string s) => int.Parse(s, CultureInfo.InvariantCulture);

    private static GridFamily Family(string name) =>
        Enum.Parse<GridFamily>(name.Replace("_", string.Empty, StringComparison.Ordinal), true);

    private static double[] Evaluate(string name, string[] a)
    {
        switch (name)
        {
            case "gauss_legendre_rings":
                var r = Sht.GaussLegendreRings(I(a[0]));
                return r.Cosines.Concat(r.Weights).ToArray();
            case "legendre_column":
                return Sht.LegendreColumn(I(a[0]), D(a[2]), I(a[1]) - I(a[0]) + 1);
            case "legendre_value":
                return new[] { Sht.LegendreValue(I(a[0]), I(a[1]), D(a[2])) };
            case "ring_weights":
                return Sht.RingWeights(new Grid(Family(a[0]), I(a[1]), 0)).Weights;
            case "synthesis_at":
                return new[] { Sht.SynthesisAt(Numbers(a[3]), I(a[0]), D(a[1]), D(a[2])) };
            case "wigner_d":
                return Sht.WignerD(I(a[0]), D(a[1]));
            case "rotate":
                return Sht.Rotate(Numbers(a[4]), I(a[0]), D(a[1]), D(a[2]), D(a[3]));
            case "power_spectrum":
                return Sht.PowerSpectrum(Numbers(a[1]), I(a[0]));
            case "spin_value":
                return new[] { Sht.SpinValue(I(a[0]), I(a[1]), I(a[2]), D(a[3])) };
            case "equal_area_rings":
                return Sht.EqualAreaRings(I(a[0]));
            case "polar":
                var p = Sht.Polar(D(a[0]), D(a[1]), new[] { D(a[2]), D(a[3]), D(a[4]) });
                return new[] { p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev };
            default:
                throw new InvalidOperationException("unknown fixture function " + name);
        }
    }

    private static IEnumerable<string[]> FileRows(string path, string name) =>
        File.ReadAllLines(path)
            .Where(l => !l.StartsWith('#') && l.StartsWith(name + "\t", StringComparison.Ordinal))
            .Select(l => l.Split('\t'));

    private static int[] Ints(string text) => text.Split(';').Select(I).ToArray();

    private static void Near(double got, double want, double tolerance, string what) =>
        Check(Math.Abs(got - want) <= tolerance, $"{what}: {got} vs {want}");

    private static void WignerAndMask()
    {
        const string w = "tests/fixtures/wigner.tsv";
        const string m = "tests/fixtures/masked.tsv";
        foreach (string[] r in FileRows(w, "w3j_big"))
        {
            int[] a = Ints(r[1]);
            Near(Sht.Wigner3j(a[0], a[1], a[2], a[3], a[4], a[5]), D(r[3]), 1e-14, "w3j " + r[1]);
        }

        foreach (string[] r in FileRows(w, "cg"))
        {
            int[] a = Ints(r[1]);
            Near(Sht.ClebschGordan(a[0], a[1], a[2], a[3], a[4], a[5]), D(r[3]), 1e-14, "cg " + r[1]);
            Near(Sht.ClebschGordanF32(a[0], a[1], a[2], a[3], a[4], a[5]), D(r[3]), 1e-5, "cg32 " + r[1]);
        }

        foreach (string[] r in FileRows(w, "gaunt"))
        {
            int[] a = Ints(r[1]);
            Near(Sht.Gaunt(a[0], a[1], a[2], a[3], a[4], a[5]), D(r[3]), 1e-14, "gaunt " + r[1]);
        }

        foreach (string[] r in FileRows(w, "w3j_all"))
        {
            int[] a = Ints(r[1]);
            var family = Sht.Wigner3jAll(a[0], a[1], a[2], a[3]);
            double[] want = Numbers(r[3]);
            Check(family.Values.Length == want.Length, "family length");
            Check(family.First == Sht.Wigner3jRange(a[0], a[1], a[2], a[3]).Low, "family first");
            for (int i = 0; i < want.Length; i++)
            {
                Near(family.Values[i], want[i], 1e-14, "family " + r[1]);
            }
        }

        foreach (string[] r in FileRows(m, "mask_m"))
        {
            string[] a = r[1].Split(';');
            double[] got = Sht.MaskCoupling(Numbers(a[1]), I(a[0]));
            double[] want = Numbers(r[3]);
            for (int i = 0; i < want.Length; i++)
            {
                Near(got[i], want[i], 1e-12, "mask_m");
            }
        }

        foreach (string[] r in FileRows(m, "mask_solve"))
        {
            string[] a = r[1].Split(';');
            double[] got = Sht.Decouple(Numbers(a[1]), I(a[0]), Numbers(a[2]));
            double[] want = Numbers(r[3]);
            for (int i = 0; i < want.Length; i++)
            {
                Near(got[i], want[i], 1e-13, "mask_solve");
            }
        }

        string argument = string.Empty;
        try
        {
            Sht.Gaunt(2000, 1, 1, 0, 0, 0);
        }
        catch (ShtException e)
        {
            argument = e.Argument;
        }

        Check(argument == "l1", "invalid gaunt names l1, got " + argument);
        var wind = Sht.VectorSynthesis(new double[6], new double[6], 1, 1.0, 1);
        Check(wind.North.Length == 12 && wind.East.Length == 12, "vector synthesis size");
    }

    private static List<string[]> Rows()
    {
        var rows = new List<string[]>();
        foreach (string line in File.ReadAllLines("tests/fixtures/values.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            Check(f.Length == 5 && f[2].Length == 0, "fixture row " + line);
            rows.Add(f);
        }

        return rows;
    }

    private static int ReplayRows(List<string[]> rows)
    {
        foreach (string[] row in rows)
        {
            double[] got = Evaluate(row[0], row[1].Split(';'));
            double[] want = Numbers(row[3]);
            Check(got.Length == want.Length, row[0] + " length");
            double tolerance = row[0].StartsWith("legendre_", StringComparison.Ordinal) ? 32768 * 2.220446049250313e-16 : 1e-12;
            double scale = row[4].Length == 0 ? 1.0 : D(row[4]);
            for (int i = 0; i < got.Length; i++)
            {
                Check(Math.Abs(got[i] - want[i]) <= tolerance * Math.Max(1.0, scale), $"{row[0]} {row[1]} item {i}: {got[i]} vs {want[i]}");
            }
        }

        return rows.Count;
    }

    private static void Replay(out int n)
    {
        n = ReplayRows(Rows());
        Check(n > 100, "fixture rows replayed");
    }

    private static void PrecisionAndRoundTrip()
    {
        float[] w32 = Sht.GaussLegendreRingsF32(3).Weights;
        double[] w64 = Sht.GaussLegendreRings(3).Weights;
        for (int i = 0; i < 3; i++)
        {
            Check(Math.Abs(w32[i] - w64[i]) < 1e-6, "f32 rings");
        }

        Check(Math.Abs(Sht.LegendreValue(0, 2, 0.5f) - Sht.LegendreValue(0, 2, 0.5)) < 1e-6, "f32 legendre");
        double[] coef = { 1.0, 0.0, 0.5, 0.0, 0.25, 0.125 };
        var grid = new Grid(GridFamily.GaussLegendre, 2, 5);
        double[] plain = Sht.Synthesis(coef, 1, grid);
        var u = Sht.SynthesisU(coef, new[] { 0.0 }, 1, grid);
        for (int i = 0; i < plain.Length; i++)
        {
            Check(plain[i] == u.Value[i] && u.Uncertainty[i] == 0.0, "synthesis_u with zero deviation");
        }

        double[] back = Sht.Analysis(plain, grid, 1);
        for (int i = 0; i < coef.Length; i++)
        {
            Check(Math.Abs(back[i] - coef[i]) < 1e-12, "analysis round trip " + i);
        }

        float[] plain32 = Sht.Synthesis(coef.Select(x => (float)x).ToArray(), 1, grid);
        for (int i = 0; i < plain.Length; i++)
        {
            Check(Math.Abs(plain32[i] - plain[i]) < 1e-5, "f32 synthesis");
        }
    }

    private static void Errors()
    {
        var grid = new Grid(GridFamily.GaussLegendre, 2, 5);
        var e = Assert<ShtException>(() => Sht.Synthesis(new double[2], 1, grid));
        Check(e.Kind == ErrorKind.Length && e.Argument == "coefficients" && e.Reason.Length > 0, "length error: " + e.Message);
        e = Assert<ShtException>(() => Sht.RingWeights(new Grid((GridFamily)9, 3, 0)));
        Check(e.Kind == ErrorKind.Invalid && e.Argument == "grid", "invalid grid: " + e.Message);
        e = Assert<ShtException>(() => Sht.LegendreValue(-1, 0, 0.0));
        Check(e.Kind == ErrorKind.Invalid && e.Argument == "m", "invalid m: " + e.Message);
        e = Assert<ShtException>(() => Sht.Polar(1.0, 1.0, new double[2]));
        Check(e.Kind == ErrorKind.Length, "polar variance length");
        Check(Sht.LegendreValue(0, 0, 0.5) > 0.0, "the process goes on after an error");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception " + typeof(T).Name);
    }

    private static int Probe()
    {
        try
        {
            Sht.LegendreValue(0, 0, 0.5);
            Console.WriteLine("loaded");
            return 0;
        }
        catch (DllNotFoundException e)
        {
            Console.WriteLine(e.Message);
            return 3;
        }
    }

    private static void LoaderMessage()
    {
        string? host = Environment.ProcessPath;
        Check(host != null, "process path");
        var info = new ProcessStartInfo(host!) { RedirectStandardOutput = true, UseShellExecute = false };
        if (Path.GetFileNameWithoutExtension(host) == "dotnet")
        {
            info.ArgumentList.Add(Assembly.GetExecutingAssembly().Location);
        }

        info.ArgumentList.Add("probe");
        info.Environment["RICEMATH_SHT_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-dir", Sht.LibraryFileName);
        using var process = Process.Start(info)!;
        string text = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        Check(process.ExitCode == 3, "probe exit code " + process.ExitCode + ": " + text);
        Check(text.Contains("RICEMATH_SHT_LIB", StringComparison.Ordinal) && text.Contains(Sht.LibraryFileName, StringComparison.Ordinal), "message: " + text);
    }

    private static void FourThreads()
    {
        var rows = Rows();
        int total = 0;
        using var barrier = new Barrier(4);
        var tasks = Enumerable.Range(0, 4).Select(_ => Task.Factory.StartNew(
            () =>
            {
                barrier.SignalAndWait();
                return ReplayRows(rows);
            },
            TaskCreationOptions.LongRunning)).ToArray();
        foreach (var t in tasks)
        {
            total += t.Result;
        }

        Check(total == 4 * rows.Count, "four threads each replayed every row");
    }
}
