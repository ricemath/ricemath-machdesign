using System;
using System.Runtime.InteropServices;

namespace Ricemath.Machdesign;

/// <summary>A value with its standard deviation (0 for an exact number).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact number: the standard deviation is 0.</summary>
    public static implicit operator Measured(double value) => new(value, 0.0);
}

/// <summary>A warning of an uncertain result: the kind is near_limit or outside_calibration.</summary>
public readonly record struct UncertaintyWarning(string Kind, string Input);

/// <summary>An uncertain result: value, standard deviation and the warning (null when there is none).</summary>
public readonly record struct Uncertain(double Value, double StdDev, UncertaintyWarning? Warning);

[StructLayout(LayoutKind.Sequential)]
internal struct Detail
{
    public int Kind;
    public nint Argument;
    public nuint ArgumentLen;
    public nint Reason;
    public nuint ReasonLen;
    public uint Line;
    public uint Start;
    public uint End;
}

[StructLayout(LayoutKind.Sequential)]
internal struct UncertainRaw
{
    public double Value;
    public double StdDev;
    public int WarningKind;
    public nint WarningInput;
    public nuint WarningInputLen;
}

[StructLayout(LayoutKind.Sequential)]
internal struct SettingInfoRaw
{
    public nint Key;
    public nuint KeyLen;
    public nint Unit;
    public nuint UnitLen;
    public nint Citation;
    public nuint CitationLen;
    public nint Locator;
    public nuint LocatorLen;
    public nint Text;
    public nuint TextLen;
    public int Exact;
}

/// <summary>An error of the library: the kind, the name of the argument and the reason.</summary>
public sealed class MachdesignException : Exception
{
    /// <summary>Make an error.</summary>
    public MachdesignException(string kind, string argument, string reason, int status = 0, uint line = 0, uint start = 0, uint end = 0, string? file = null)
        : base(Text(kind, argument, reason, line, file))
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
        Status = status;
        Line = line;
        Start = start;
        End = end;
        File = file;
    }

    /// <summary>The kind, for example OutOfRange, NotFinite, BadStdDev or UnknownKey.</summary>
    public string Kind { get; }

    /// <summary>The name of the argument (or the key of a setting); empty when none.</summary>
    public string Argument { get; }

    /// <summary>The reason as text.</summary>
    public string Reason { get; }

    /// <summary>The status code of the C library.</summary>
    public int Status { get; }

    /// <summary>The line of a config error (0 when none).</summary>
    public uint Line { get; }

    /// <summary>The first byte of the fault in a config text.</summary>
    public uint Start { get; }

    /// <summary>The byte after the fault in a config text.</summary>
    public uint End { get; }

    /// <summary>The file that was read, or null.</summary>
    public string? File { get; }

    private static string Text(string kind, string argument, string reason, uint line, string? file)
    {
        string head = file is null ? string.Empty : file + ": ";
        if (line != 0)
        {
            head += $"line {line}: ";
        }

        string text = head + kind;
        if (argument.Length != 0)
        {
            text += $" ('{argument}')";
        }

        return reason.Length != 0 ? text + ": " + reason : text;
    }
}

/// <summary>The functions of the C library of ricemath-machdesign, one static method for each call.</summary>
public static partial class Machdesign
{
    private static readonly object DefaultLock = new();
    private static Settings? defaultSettings;

    internal static Settings CurrentSettings
    {
        get
        {
            lock (DefaultLock)
            {
                return defaultSettings ??= new Settings();
            }
        }
    }

    /// <summary>Set the settings that a call without a settings argument uses. The call keeps a copy.</summary>
    public static void SetDefaultSettings(Settings settings)
    {
        Settings copy = settings.Copy();
        lock (DefaultLock)
        {
            defaultSettings = copy;
        }
    }

    /// <summary>A copy of the settings that a call without a settings argument uses.</summary>
    public static Settings DefaultSettings() => CurrentSettings.Copy();

    private static string Kind(int status) => status switch
    {
        1 => "NullPointer",
        2 => "Internal",
        3 => "BadUtf8",
        4 => "BadArgument",
        5 => "LengthMismatch",
        10 or 33 => "OutOfRange",
        11 => "NotFinite",
        12 => "BadSetting",
        20 => "BadStdDev",
        21 => "BadCorrelation",
        22 => "Unavailable",
        30 => "UnknownKey",
        31 => "UnknownSet",
        32 => "BadNumber",
        34 => "NegativeStdDev",
        35 => "BadSyntax",
        36 => "TooDeep",
        37 => "DuplicateKey",
        38 => "DuplicateSection",
        39 => "NotSupported",
        _ => "Unknown",
    };

    private static string Utf8(nint pointer, nuint length) =>
        pointer == 0 ? string.Empty : Marshal.PtrToStringUTF8(pointer, (int)length) ?? string.Empty;

    internal static void Check(int status, in Detail detail, string? key, string? file = null)
    {
        if (status == 0)
        {
            return;
        }

        string argument = Utf8(detail.Argument, detail.ArgumentLen);
        if (argument.Length == 0 && key is not null)
        {
            argument = key;
        }

        throw new MachdesignException(Kind(status), argument, Utf8(detail.Reason, detail.ReasonLen), status, detail.Line, detail.Start, detail.End, file);
    }

    internal static string Text(nint pointer, nuint length) => Utf8(pointer, length);
}

internal static class Uncertainty
{
    internal delegate int PlainForm(ReadOnlySpan<Measured> inputs, out UncertainRaw result, out Detail detail);

    internal delegate int CorrelatedForm(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation, out UncertainRaw result, Span<double> gradient, out Detail detail);

    internal static Uncertain Run(string name, Measured[] inputs, double[,]? correlation, PlainForm plain, CorrelatedForm correlated)
    {
        int n = inputs.Length;
        UncertainRaw raw;
        Detail detail;
        int status;
        if (correlation is null)
        {
            status = plain(inputs, out raw, out detail);
        }
        else
        {
            if (correlation.GetLength(0) != n || correlation.GetLength(1) != n)
            {
                throw new ArgumentException($"correlation of {name} must be a {n} x {n} matrix", nameof(correlation));
            }

            double[] values = new double[n];
            double[] stdDevs = new double[n];
            double[] flat = new double[n * n];
            for (int i = 0; i < n; i++)
            {
                values[i] = inputs[i].Value;
                stdDevs[i] = inputs[i].StdDev;
                for (int j = 0; j < n; j++)
                {
                    flat[(i * n) + j] = correlation[i, j];
                }
            }

            status = correlated(values, stdDevs, flat, out raw, new double[n], out detail);
        }

        Machdesign.Check(status, in detail, name);
        UncertaintyWarning? warning = raw.WarningKind == 0
            ? null
            : new UncertaintyWarning(
                raw.WarningKind == 1 ? "near_limit" : raw.WarningKind == 2 ? "outside_calibration" : "unknown",
                Machdesign.Text(raw.WarningInput, raw.WarningInputLen));
        return new Uncertain(raw.Value, raw.StdDev, warning);
    }
}
