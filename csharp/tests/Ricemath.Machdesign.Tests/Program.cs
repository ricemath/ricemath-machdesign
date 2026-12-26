using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using Ricemath.Machdesign;

// Tests of the assembly Ricemath.Machdesign. The project has no test framework (no package source at build time):
// each test is a named function, and the program exits with 1 when one fails.
string root = FindRoot();
// Names of the reference rows that differ from the function names (the same table as the Python tests).
var Aliases = new Dictionary<string, string>
{
        ["shaft_goodman"] = "shaft_diameter_de_goodman",
        ["shaft_elliptic"] = "shaft_diameter_de_elliptic",
        ["shaft_safety_goodman"] = "shaft_safety_factor_de_goodman",
        ["shaft_safety_elliptic"] = "shaft_safety_factor_de_elliptic",
        ["gear_bending"] = "gear_tooth_bending_stress",
        ["gear_contact"] = "gear_tooth_contact_stress",
        ["elastic"] = "elastic_coefficient",
        ["bearing_life"] = "bearing_l10_life",
        ["bearing_hours"] = "bearing_l10_hours",
        ["bearing_load"] = "bearing_equivalent_radial_load",
        ["spring_rate"] = "helical_spring_rate",
        ["spring_stress"] = "helical_spring_stress",
        ["spring_stress_k"] = "helical_spring_stress_k",
        ["spring_direct_shear_factor"] = "helical_spring_direct_shear_factor",
        ["intensity"] = "mode_i_stress_intensity",
        ["critical"] = "critical_crack_length",
        ["neuber"] = "notch_sensitivity_neuber",
        ["peterson"] = "notch_sensitivity_peterson",
        ["notch_factor"] = "fatigue_notch_factor",
        ["c_si"] = "paris_c_to_si",
        ["sines"] = "sines_criterion",
        ["crossland"] = "crossland_criterion",
        ["rect_rn"] = "neutral_radius_rectangle",
        ["circle_rn"] = "neutral_radius_circle",
        ["trap_rn"] = "neutral_radius_trapezoid",
        ["t_rn"] = "neutral_radius_t_section",
        ["rect_e"] = "curved_beam_eccentricity_rectangle",
        ["circle_e"] = "curved_beam_eccentricity_circle",
        ["screw_raise"] = "power_screw_raise_torque",
        ["screw_lower"] = "power_screw_lower_torque",
        ["screw_eff"] = "power_screw_efficiency",
        ["fit_p"] = "interference_fit_pressure",
        ["clutch_wear"] = "clutch_torque_uniform_wear",
        ["clutch_pressure"] = "clutch_torque_uniform_pressure",
};
var failures = new List<string>();
int passed = 0;

void Run(string name, Action body)
{
    try
    {
        body();
        passed++;
    }
    catch (Exception error)
    {
        failures.Add($"{name}: {error.Message}");
    }
}

void Ensure(bool condition, string message)
{
    if (!condition)
    {
        throw new InvalidOperationException(message);
    }
}

Run("coverage: each function of the C header has a method or is in OpenForms", () =>
{
    string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_machdesign.h"));
    var names = Regex.Matches(header, @"int32_t rm_machdesign_(\w+)\(").Select(m => m.Groups[1].Value).ToList();
    Ensure(names.Count > 0, "no function found in the header");
    var methods = typeof(Machdesign).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
    var open = Machdesign.OpenForms.ToHashSet();
    int wrapped = 0;
    var missing = new List<string>();
    foreach (string name in names)
    {
        if (name.StartsWith("settings", StringComparison.Ordinal))
        {
            continue;
        }

        string baseName = Regex.Replace(name, "(_u|_propagate|_with|_batch)$", string.Empty);
        if (name.EndsWith("_batch", StringComparison.Ordinal))
        {
            continue;
        }

        if (methods.Contains(Pascal(baseName)))
        {
            wrapped++;
        }
        else if (!open.Contains(name) && !open.Contains(baseName) && !open.Contains(baseName + "_with"))
        {
            missing.Add(name);
        }
    }

    Ensure(missing.Count == 0, "no method and not open: " + string.Join(", ", missing));
    Ensure(wrapped > 0, "no function is wrapped");
    foreach (string name in open)
    {
        Ensure(names.Contains(name), "OpenForms names a function that the header does not have: " + name);
    }

    // Each function with an uncertain form in the header has a method with Measured arguments.
    foreach (string name in names.Where(n => n.EndsWith("_u", StringComparison.Ordinal)))
    {
        string baseName = name[..^2];
        if (open.Contains(baseName) || open.Contains(baseName + "_with") || !methods.Contains(Pascal(baseName)))
        {
            continue;
        }

        bool found = typeof(Machdesign).GetMethods().Any(m => m.Name == Pascal(baseName) && m.ReturnType == typeof(Uncertain));
        Ensure(found, "no uncertain form of " + baseName);
    }
});

Run("replay: reference rows of tests/data give the value of the oracle", () =>
{
    int count = 0;
    foreach (string path in Directory.GetFiles(Path.Combine(root, "tests", "data"), "*.tsv").OrderBy(p => p, StringComparer.Ordinal))
    {
        foreach (string line in File.ReadAllLines(path))
        {
            string[] cols = line.Split('\t');
            if (cols.Length < 3 || cols[2].Contains(',', StringComparison.Ordinal))
            {
                continue;
            }

            string raw = Regex.Replace(cols[0], @"\d+$", string.Empty);
            string name = Aliases.TryGetValue(raw, out string? alias) ? alias : raw;
            if (!double.TryParse(cols[2], NumberStyles.Float, CultureInfo.InvariantCulture, out double expected))
            {
                continue;
            }

            double[] values;
            try
            {
                values = cols[1].Split(',').Select(v => double.Parse(v, NumberStyles.Float, CultureInfo.InvariantCulture)).ToArray();
            }
            catch (FormatException)
            {
                continue;
            }

            MethodInfo? method = typeof(Machdesign).GetMethods(BindingFlags.Public | BindingFlags.Static).FirstOrDefault(m =>
                m.Name == Pascal(name) && m.ReturnType == typeof(double)
                && m.GetParameters().Count(p => p.ParameterType == typeof(double)) == values.Length
                && m.GetParameters().All(p => p.ParameterType == typeof(double) || p.ParameterType == typeof(Settings)));
            if (method is null)
            {
                continue;
            }

            double got = (double)method.Invoke(null, BuildArguments(method, values))!;
            if (double.IsFinite(expected) && expected != 0.0)
            {
                Ensure(Math.Abs(got - expected) / Math.Abs(expected) < 1e-9, $"{cols[0]}: {got} differs from {expected}");
            }

            count++;
        }
    }

    Ensure(count > 60, $"only {count} rows were replayed");
});

Run("errors: each function refuses a number that is not finite", () =>
{
    int count = 0;
    foreach (MethodInfo method in typeof(Machdesign).GetMethods(BindingFlags.Public | BindingFlags.Static))
    {
        ParameterInfo[] ps = method.GetParameters();
        if (ps.Any(p => p.ParameterType == typeof(Measured)) || ps.Length == 0 || method.DeclaringType != typeof(Machdesign))
        {
            continue;
        }

        if (ps.Any(p => p.ParameterType != typeof(double) && p.ParameterType != typeof(Settings) && p.ParameterType != typeof(string) && !p.ParameterType.IsEnum))
        {
            continue;
        }

        object?[] args = ps.Select(p => p.ParameterType == typeof(double) ? 1.0
            : p.ParameterType == typeof(string) ? "nasa_rp1123"
            : p.ParameterType.IsEnum ? Enum.ToObject(p.ParameterType, 0) : null).ToArray();
        int last = Array.FindLastIndex(ps, p => p.ParameterType == typeof(double));
        if (last < 0)
        {
            continue;
        }

        args[last] = double.NaN;
        try
        {
            method.Invoke(null, args);
        }
        catch (TargetInvocationException error) when (error.InnerException is MachdesignException)
        {
            count++;
            continue;
        }

        throw new InvalidOperationException(method.Name + " accepted NaN");
    }

    Ensure(count > 60, $"only {count} functions were checked");
});

Run("errors: kind, argument and reason", () =>
{
    MachdesignException e = Assert<MachdesignException>(() => Machdesign.BoltTorque(0.2, 0.01, -1.0));
    Ensure(e.Kind == "OutOfRange" && e.Argument == "force", $"{e.Kind} {e.Argument} {e.Reason}");
    Assert<MachdesignException>(() => Machdesign.SizeFactor("no_such_set", 0.02));
    Ensure(Machdesign.Calibrations().ContainsKey("nasa_rp1123"), "calibration key");
    Ensure(Machdesign.SizeFactor("nasa_rp1123", 0.02) > 0.0, "size factor");
    Ensure(Machdesign.HelicalSpringActiveCoils(SpringEnd.Squared, 10.0) == 8.0, "active coils");
    var r = Machdesign.MohrCircle2d(1e8, 0.0, 2e7);
    Ensure(r.Sigma1Pa > r.Sigma2Pa, "mohr circle result");
});

Run("uncertain numbers: standard deviations, correlation, note", () =>
{
    Uncertain a = Machdesign.BoltTorque(new Measured(0.2, 0.02), 0.01, 1000.0);
    Ensure(Math.Abs(a.Value - 2.0) < 1e-12 && Math.Abs(a.StdDev - 0.2) < 1e-12 && a.Warning is null, "bolt torque");
    double[,] eye = { { 1, 0, 0 }, { 0, 1, 0 }, { 0, 0, 1 } };
    Uncertain b = Machdesign.BoltTorque(new Measured(0.2, 0.02), new Measured(0.01, 0.001), 1000.0, eye);
    Uncertain c = Machdesign.BoltTorque(new Measured(0.2, 0.02), new Measured(0.01, 0.001), 1000.0);
    Ensure(b.StdDev == c.StdDev, "identity correlation is the independent case");
    double[,] full = { { 1, 1, 0 }, { 1, 1, 0 }, { 0, 0, 1 } };
    Ensure(Machdesign.BoltTorque(new Measured(0.2, 0.02), new Measured(0.01, 0.001), 1000.0, full).StdDev > c.StdDev, "correlated");
    Assert<ArgumentException>(() => Machdesign.BoltTorque(1.0, 1.0, 1.0, new double[,] { { 1.0 } }));
    Assert<MachdesignException>(() => Machdesign.BoltTorque(new Measured(0.2, -1.0), 0.01, 1000.0));
    Uncertain exact = Machdesign.BoltTorque(new Measured(0.2, 0.0), 0.01, 1000.0);
    Ensure(exact.Value == Machdesign.BoltTorque(0.2, 0.01, 1000.0) && exact.StdDev == 0.0, "exact input");
});

Run("settings: the cases of spec/config_cases.tsv", () =>
{
    int count = 0;
    foreach (string line in File.ReadAllLines(Path.Combine(root, "spec", "config_cases.tsv")))
    {
        if (line.Length == 0 || line.StartsWith('#') || line.StartsWith("id\t", StringComparison.Ordinal))
        {
            continue;
        }

        string[] c = line.Split('\t');
        string text = c[2].Replace("\\n", "\n", StringComparison.Ordinal).Replace("\\r", "\r", StringComparison.Ordinal).Replace("\\t", "\t", StringComparison.Ordinal);
        string[] expect = c[3].Split(' ');
        using var s = new Settings();
        Func<int> apply = () => c[1] == "yaml" ? s.ApplyYaml(text) : s.ApplyEnvText(text);
        if (expect[0] == "ok")
        {
            Ensure(apply() == int.Parse(expect[1], CultureInfo.InvariantCulture), c[0] + ": applied count");
        }
        else
        {
            MachdesignException e = Assert<MachdesignException>(() => apply());
            Ensure(e.Kind == expect[1] && e.Line == uint.Parse(expect[2], CultureInfo.InvariantCulture) && e.Start < e.End, $"{c[0]}: {e.Kind} line {e.Line}");
        }

        foreach (string check in (c.Length > 4 ? c[4] : string.Empty).Split(';', StringSplitOptions.RemoveEmptyEntries))
        {
            string[] kv = check.Split('=');
            double[] want = kv[1].Split(' ').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();
            Measured got = s.Get(kv[0]);
            Ensure(got.Value == want[0] && got.StdDev == want[1], $"{c[0]}: {kv[0]} is {got}");
        }

        count++;
    }

    Ensure(count > 0, "no case found");
});

Run("settings: file, variables, default, YAML, describe", () =>
{
    string dir = Path.Combine(Path.GetTempPath(), "machdesign-" + Guid.NewGuid().ToString("N"));
    Directory.CreateDirectory(dir);
    try
    {
        string file = Path.Combine(dir, "machdesign.yml");
        File.WriteAllText(file, "machdesign:\n  constants.gravitational_constant: 6.7e-11\n");
        using Settings fromFile = Settings.FromFile(file);
        Ensure(fromFile.Get("constants.gravitational_constant").Value == 6.7e-11, "from file");
        MachdesignException missing = Assert<MachdesignException>(() => Settings.FromFile(Path.Combine(dir, "none.yml")));
        Ensure(missing.Kind == "File", "missing file kind");
        using Settings fromEnv = Settings.FromEnvironment(new Dictionary<string, string>
        {
            ["PATH"] = "/bin",
            ["RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT"] = "3e8",
        });
        Ensure(fromEnv.Get("constants.speed_of_light").Value == 3e8, "from variables");
        using Settings back = Settings.FromYaml(fromFile.Yaml());
        Ensure(back.Fingerprint() == fromFile.Fingerprint(), "YAML round trip");
        back.Validate();
        string text = fromFile.DescribeText();
        Ensure(text.Contains("origin: file " + file, StringComparison.Ordinal), "origin of the file");
        Ensure(fromFile.Describe().Any(d => d.Key == "constants.gravitational_constant" && d.Origin.StartsWith("file ", StringComparison.Ordinal)), "describe");
        Ensure(new Settings().Describe().All(d => d.Origin == "default"), "default origin");

        double before = Machdesign.EnduranceLimitEstimate(600e6);
        using Settings changed = new Settings().Set("endurance_limit.ratio", 0.4);
        Ensure(Machdesign.EnduranceLimitEstimate(600e6, changed) != before, "settings argument");
        Machdesign.SetDefaultSettings(changed);
        Ensure(Machdesign.EnduranceLimitEstimate(600e6) == Machdesign.EnduranceLimitEstimate(600e6, changed), "default settings");
        Machdesign.SetDefaultSettings(new Settings());
        Ensure(Machdesign.EnduranceLimitEstimate(600e6) == before, "default settings reset");
        Assert<MachdesignException>(() => new Settings().Get("no.such.key"));
    }
    finally
    {
        Directory.Delete(dir, true);
    }
});

Run("threads: four threads call the library and get the same result", () =>
{
    double want = Machdesign.VonMisesStress(80e6, -20e6, 30e6, 25e6, -10e6, 15e6);
    var bad = new List<string>();
    var threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
    {
        using var own = new Settings();
        for (int k = 0; k < 2000; k++)
        {
            double got = Machdesign.VonMisesStress(80e6, -20e6, 30e6, 25e6, -10e6, 15e6);
            if (got != want || Machdesign.EnduranceLimitEstimate(600e6, own) <= 0.0)
            {
                lock (bad)
                {
                    bad.Add($"thread {i}");
                }

                return;
            }
        }
    })).ToList();
    threads.ForEach(t => t.Start());
    threads.ForEach(t => t.Join());
    Ensure(bad.Count == 0, string.Join(", ", bad));
});

Run("page: the example of csharp/README.md runs and prints its output", () =>
{
    string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
    Ensure(page.Contains("<!-- user-page -->", StringComparison.Ordinal), "mark");
    Ensure(!page.Contains("nuget.org", StringComparison.OrdinalIgnoreCase), "the page names a registry");
    var blocks = Regex.Matches(page, "```(\\w+)\\n(.*?)```", RegexOptions.Singleline).ToList();
    string code = blocks.First(b => b.Groups[1].Value == "csharp" && b.Groups[2].Value.Contains("// example", StringComparison.Ordinal)).Groups[2].Value;
    string expected = blocks.First(b => b.Groups[1].Value == "text").Groups[2].Value;
    string dir = Path.Combine(Path.GetTempPath(), "machdesign-page-" + Guid.NewGuid().ToString("N"));
    Directory.CreateDirectory(dir);
    try
    {
        string project = Path.Combine(root, "csharp", "Ricemath.Machdesign", "Ricemath.Machdesign.csproj");
        File.WriteAllText(Path.Combine(dir, "Example.csproj"), "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <OutputType>Exe</OutputType>\n    <TargetFramework>net10.0</TargetFramework>\n    <Nullable>enable</Nullable>\n    <RestoreSources></RestoreSources>\n  </PropertyGroup>\n  <ItemGroup>\n    <ProjectReference Include=\"" + project + "\" />\n  </ItemGroup>\n</Project>\n");
        File.WriteAllText(Path.Combine(dir, "nuget.config"), "<configuration><packageSources><clear /></packageSources></configuration>\n");
        File.WriteAllText(Path.Combine(dir, "Program.cs"), code);
        var info = new ProcessStartInfo("dotnet", "run --project Example.csproj") { WorkingDirectory = dir, RedirectStandardOutput = true, RedirectStandardError = true };
        info.Environment["DOTNET_NOLOGO"] = "1";
        info.Environment["CARGO_TARGET_DIR"] = Environment.GetEnvironmentVariable("CARGO_TARGET_DIR") ?? Path.Combine(root, "target");
        using Process process = Process.Start(info)!;
        string output = process.StandardOutput.ReadToEnd();
        string err = process.StandardError.ReadToEnd();
        process.WaitForExit();
        Ensure(process.ExitCode == 0, "example failed: " + output + err);
        Ensure(output.Replace("\r\n", "\n", StringComparison.Ordinal) == expected, "output differs from the page:\n" + output);
    }
    finally
    {
        Directory.Delete(dir, true);
    }
});

Console.WriteLine($"machdesign csharp: {passed} tests passed, {failures.Count} failed");
foreach (string failure in failures)
{
    Console.Error.WriteLine("FAIL " + failure);
}

return failures.Count == 0 ? 0 : 1;

static string Pascal(string name) => string.Concat(name.Split('_').Select(p => p.Length == 0 ? p : char.ToUpperInvariant(p[0]) + p[1..]));

static object?[] BuildArguments(MethodInfo method, double[] values)
{
    int next = 0;
    return method.GetParameters().Select(p => p.ParameterType == typeof(double) ? (object?)values[next++] : null).ToArray();
}

static T Assert<T>(Action body)
    where T : Exception
{
    try
    {
        body();
    }
    catch (T error)
    {
        return error;
    }

    throw new InvalidOperationException("no " + typeof(T).Name + " was thrown");
}

static string FindRoot()
{
    for (DirectoryInfo? dir = new(AppContext.BaseDirectory); dir is not null; dir = dir.Parent)
    {
        if (File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_machdesign.h")))
        {
            return dir.FullName;
        }
    }

    throw new InvalidOperationException("repository root not found");
}

