#nullable enable
using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Sht;

internal static unsafe partial class Native
{
    static Native()
    {
        Loader.Register();
    }
}

internal static class Loader
{
    internal const string Variable = "RICEMATH_SHT_LIB";

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_sht_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_sht_capi.dylib" : "libricemath_sht_capi.so";
    }

    internal static void Register()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    private static string Rid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string file = FileName();
        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException($"The environment variable {Variable} names '{env}', and that file did not load. Set it to the full path of {file}.");
        }

        foreach (string dir in new[] { AppContext.BaseDirectory, Path.GetDirectoryName(assembly.Location) ?? string.Empty })
        {
            string packaged = Path.Combine(dir, "runtimes", Rid(), "native", file);
            if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException($"The C library {file} was not found. Set the environment variable {Variable} to the full path of {file}.");
    }
}
