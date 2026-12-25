using System;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Ricemath.Machdesign;

/// <summary>Finds the C library: RICEMATH_MACHDESIGN_LIB, the folder of the assembly, then a build tree (target/).</summary>
internal static class Loader
{
    // The resolver must be set before the first call of the C library; a module initializer does it.
#pragma warning disable CA2255
    [ModuleInitializer]
#pragma warning restore CA2255
    internal static void Init() => NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    private static string FileName() =>
        OperatingSystem.IsWindows() ? "ricemath_machdesign_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_machdesign_capi.dylib"
        : "libricemath_machdesign_capi.so";

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return IntPtr.Zero;
        }

        foreach (string candidate in Candidates())
        {
            if (File.Exists(candidate))
            {
                return NativeLibrary.Load(candidate);
            }
        }

        throw new DllNotFoundException("library of ricemath-machdesign-capi not found; build it with `cargo build -p ricemath-machdesign-capi` or set RICEMATH_MACHDESIGN_LIB");
    }

    private static string[] Candidates()
    {
        string file = FileName();
        var list = new System.Collections.Generic.List<string>();
        string? given = Environment.GetEnvironmentVariable("RICEMATH_MACHDESIGN_LIB");
        if (!string.IsNullOrEmpty(given))
        {
            list.Add(given);
        }

        list.Add(Path.Combine(AppContext.BaseDirectory, file));
        var roots = new System.Collections.Generic.List<string>();
        string? target = Environment.GetEnvironmentVariable("CARGO_TARGET_DIR");
        if (!string.IsNullOrEmpty(target))
        {
            roots.Add(target);
        }

        for (DirectoryInfo? dir = new(AppContext.BaseDirectory); dir is not null; dir = dir.Parent)
        {
            roots.Add(Path.Combine(dir.FullName, "target"));
        }

        var built = new System.Collections.Generic.List<string>();
        foreach (string root in roots)
        {
            foreach (string profile in new[] { "release", "debug" })
            {
                built.Add(Path.Combine(root, profile, file));
            }
        }

        // In a build tree the newest library wins.
        built.Sort((a, b) => File.GetLastWriteTimeUtc(b).CompareTo(File.GetLastWriteTimeUtc(a)));
        list.AddRange(built);
        return list.ToArray();
    }
}
