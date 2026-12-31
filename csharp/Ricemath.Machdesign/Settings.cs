using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

namespace Ricemath.Machdesign;

/// <summary>One line of <see cref="Settings.Describe"/>: a setting in use with its source.</summary>
public readonly record struct SettingDescription(string Key, double Value, double StdDev, string Unit, string Citation, string Origin);

/// <summary>
/// All settings of the library. The C library parses all text (config files, .env text, variables);
/// this class only reads files and the environment. A Settings is not shared between threads that change it.
/// </summary>
public sealed unsafe class Settings : IDisposable
{
    private const string EnvPrefix = "RICEMATH_MACHDESIGN_";
    private readonly nuint size;
    private readonly Dictionary<string, string> origins = new();
    private void* block;

    /// <summary>The default settings.</summary>
    public Settings()
    {
        size = Native.rm_machdesign_settings_size();
        block = NativeMemory.AlignedAlloc(size, Native.rm_machdesign_settings_align());
        int status = Native.rm_machdesign_settings_default((nint)block, out Detail detail);
        Machdesign.Check(status, in detail, null);
    }

    /// <summary>Gives the memory back when <see cref="Dispose"/> was not called.</summary>
    ~Settings() => Free();

    internal nint Address => block == null ? throw new ObjectDisposedException(nameof(Settings)) : (nint)block;

    /// <summary>The defaults, or a copy of baseSettings, then the machdesign section of the file.</summary>
    public static Settings FromFile(string path, Settings? baseSettings = null)
    {
        Settings result = baseSettings?.Copy() ?? new Settings();
        result.ApplyYaml(ReadFile(path), path);
        return result;
    }

    /// <summary>The defaults, or a copy of baseSettings, then the text of a config file.</summary>
    public static Settings FromYaml(string text, Settings? baseSettings = null)
    {
        Settings result = baseSettings?.Copy() ?? new Settings();
        result.ApplyYaml(text);
        return result;
    }

    /// <summary>The defaults, or a copy of baseSettings, then the text of a .env file.</summary>
    public static Settings FromEnvText(string text, Settings? baseSettings = null)
    {
        Settings result = baseSettings?.Copy() ?? new Settings();
        result.ApplyEnvText(text);
        return result;
    }

    /// <summary>The defaults, or a copy of baseSettings, then the variables RICEMATH_MACHDESIGN_* (the process environment when variables is null).</summary>
    public static Settings FromEnvironment(IDictionary<string, string>? variables = null, Settings? baseSettings = null)
    {
        Settings result = baseSettings?.Copy() ?? new Settings();
        result.ApplyEnvironment(variables);
        return result;
    }

    /// <summary>An independent copy.</summary>
    public Settings Copy()
    {
        var other = new Settings();
        Buffer.MemoryCopy(block, other.block, size, size);
        foreach (KeyValuePair<string, string> pair in origins)
        {
            other.origins[pair.Key] = pair.Value;
        }

        return other;
    }

    /// <summary>Apply config text; returns the number of lines applied. Nothing changes on an error.</summary>
    public int ApplyYaml(string text, string? file = null)
    {
        byte[] data = Encoding.UTF8.GetBytes(text);
        Dictionary<string, string> before = Flat();
        int status = Native.rm_machdesign_settings_apply_yaml(Address, data, (nuint)data.Length, out nuint applied, out Detail detail);
        Machdesign.Check(status, in detail, null, file);
        Mark(before, file is null ? "text" : "file " + file);
        return (int)applied;
    }

    /// <summary>Apply the text of a .env file; returns the number of lines applied.</summary>
    public int ApplyEnvText(string text, string? file = null)
    {
        byte[] data = Encoding.UTF8.GetBytes(text);
        Dictionary<string, string> before = Flat();
        int status = Native.rm_machdesign_settings_apply_env_text(Address, data, (nuint)data.Length, out nuint applied, out Detail detail);
        Machdesign.Check(status, in detail, null, file);
        Mark(before, file is null ? ".env text" : ".env file " + file);
        return (int)applied;
    }

    /// <summary>Apply each variable RICEMATH_MACHDESIGN_* (sorted by name); returns the count. The process environment is used when variables is null.</summary>
    public int ApplyEnvironment(IDictionary<string, string>? variables = null)
    {
        var all = new SortedDictionary<string, string>(StringComparer.Ordinal);
        if (variables is null)
        {
            foreach (DictionaryEntry entry in Environment.GetEnvironmentVariables())
            {
                all[(string)entry.Key] = (string?)entry.Value ?? string.Empty;
            }
        }
        else
        {
            foreach (KeyValuePair<string, string> pair in variables)
            {
                all[pair.Key] = pair.Value;
            }
        }

        int count = 0;
        foreach (KeyValuePair<string, string> pair in all)
        {
            if (!pair.Key.StartsWith(EnvPrefix, StringComparison.Ordinal))
            {
                continue;
            }

            byte[] name = Encoding.UTF8.GetBytes(pair.Key);
            byte[] value = Encoding.UTF8.GetBytes(pair.Value);
            Dictionary<string, string> before = Flat();
            int status = Native.rm_machdesign_settings_apply_env_var(Address, name, (nuint)name.Length, value, (nuint)value.Length, out int used, out Detail detail);
            Machdesign.Check(status, in detail, pair.Key);
            Mark(before, "environment variable " + pair.Key);
            count += used;
        }

        return count;
    }

    /// <summary>Read one setting by its key (name, name_sd or field.coefficient).</summary>
    public Measured Get(string key)
    {
        byte[] kb = Encoding.UTF8.GetBytes(key);
        int status = Native.rm_machdesign_settings_get(Address, kb, (nuint)kb.Length, out Measured value, out Detail detail);
        Machdesign.Check(status, in detail, key);
        return value;
    }

    /// <summary>Set one setting to a value with a standard deviation.</summary>
    public Settings Set(string key, double value, double stdDev = 0.0)
    {
        Dictionary<string, string> before = Flat();
        byte[] kb = Encoding.UTF8.GetBytes(key);
        int status = Native.rm_machdesign_settings_set(Address, kb, (nuint)kb.Length, value, stdDev, out Detail detail);
        Machdesign.Check(status, in detail, key);
        Mark(before, "program");
        return this;
    }

    /// <summary>Set one setting to the exact fraction num / den.</summary>
    public Settings SetFraction(string key, long num, long den)
    {
        Dictionary<string, string> before = Flat();
        byte[] kb = Encoding.UTF8.GetBytes(key);
        int status = Native.rm_machdesign_settings_set_fraction(Address, kb, (nuint)kb.Length, num, den, out Detail detail);
        Machdesign.Check(status, in detail, key);
        Mark(before, "program");
        return this;
    }

    /// <summary>Select a named set (setKey) for a set field (key).</summary>
    public Settings SetNamed(string key, string setKey)
    {
        Dictionary<string, string> before = Flat();
        byte[] kb = Encoding.UTF8.GetBytes(key);
        byte[] sb = Encoding.UTF8.GetBytes(setKey);
        int status = Native.rm_machdesign_settings_set_named(Address, kb, (nuint)kb.Length, sb, (nuint)sb.Length, out Detail detail);
        Machdesign.Check(status, in detail, key);
        Mark(before, "program");
        return this;
    }

    /// <summary>The settings as config text (section machdesign).</summary>
    public string Yaml()
    {
        int status = Native.rm_machdesign_settings_yaml(Address, Span<byte>.Empty, 0, out nuint needed, out Detail detail);
        Machdesign.Check(status, in detail, null);
        byte[] buffer = new byte[Math.Max((int)needed, 1)];
        status = Native.rm_machdesign_settings_yaml(Address, buffer, needed, out needed, out detail);
        Machdesign.Check(status, in detail, null);
        return Encoding.UTF8.GetString(buffer, 0, (int)needed);
    }

    /// <summary>FNV-1a (64 bit) of the config text. It names a set of settings; it is not a security hash.</summary>
    public ulong Fingerprint()
    {
        int status = Native.rm_machdesign_settings_fingerprint(Address, out ulong value, out Detail detail);
        Machdesign.Check(status, in detail, null);
        return value;
    }

    /// <summary>Check that all settings are finite and in range.</summary>
    public void Validate()
    {
        int status = Native.rm_machdesign_settings_validate(Address, out Detail detail);
        Machdesign.Check(status, in detail, null);
    }

    /// <summary>For each setting in use: the value, standard deviation, unit, citation and origin (default, file, .env file, environment variable or program).</summary>
    public IReadOnlyList<SettingDescription> Describe()
    {
        Dictionary<string, (string Unit, string Citation)> info = Info();
        var rows = new List<SettingDescription>();
        string field = string.Empty;
        string[] lines = Yaml().Split('\n');
        for (int i = 1; i < lines.Length; i++)
        {
            string line = lines[i];
            int hash = line.IndexOf('#', StringComparison.Ordinal);
            string code = hash < 0 ? line : line[..hash];
            string comment = hash < 0 ? string.Empty : line[(hash + 1)..].Trim();
            int colon = code.IndexOf(':', StringComparison.Ordinal);
            if (colon < 0)
            {
                continue;
            }

            string name = code[..colon].Trim();
            string value = code[(colon + 1)..].Trim();
            bool nested = code.StartsWith("    ", StringComparison.Ordinal);
            if (!nested && value.Length == 0)
            {
                field = name;
                continue;
            }

            string key = nested ? field + "." + name : name;
            if (key.EndsWith("_sd", StringComparison.Ordinal) || name == "set")
            {
                continue;
            }

            info.TryGetValue(nested ? field : name, out (string Unit, string Citation) meta);
            Measured m = Get(key);
            rows.Add(new SettingDescription(
                key,
                m.Value,
                m.StdDev,
                string.IsNullOrEmpty(meta.Unit) ? "-" : meta.Unit,
                comment.Length != 0 ? comment : meta.Citation,
                origins.TryGetValue(key, out string? origin) ? origin : "default"));
        }

        return rows;
    }

    /// <summary>The text form of <see cref="Describe"/>: three lines for each setting.</summary>
    public string DescribeText()
    {
        var sb = new StringBuilder();
        foreach (SettingDescription row in Describe())
        {
            sb.Append(CultureInfo.InvariantCulture, $"{row.Key} = {row.Value:R} +- {row.StdDev:R} {row.Unit}\n    source: {row.Citation}\n    origin: {row.Origin}\n");
        }

        return sb.ToString();
    }

    /// <summary>Free the native block.</summary>
    public void Dispose()
    {
        Free();
        GC.SuppressFinalize(this);
    }

    private static string ReadFile(string path)
    {
        try
        {
            return File.ReadAllText(path, Encoding.UTF8);
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException)
        {
            throw new MachdesignException("File", path, error.Message, 0, 0, 0, 0, path);
        }
    }

    private static Dictionary<string, (string Unit, string Citation)> Info()
    {
        var result = new Dictionary<string, (string, string)>();
        nuint count = Native.rm_machdesign_settings_info_count();
        for (nuint index = 0; index < count; index++)
        {
            int status = Native.rm_machdesign_settings_info(index, out SettingInfoRaw raw, out Detail detail);
            Machdesign.Check(status, in detail, null);
            result[Machdesign.Text(raw.Key, raw.KeyLen)] = (Machdesign.Text(raw.Unit, raw.UnitLen), Machdesign.Text(raw.Citation, raw.CitationLen));
        }

        return result;
    }

    private Dictionary<string, string> Flat()
    {
        var flat = new Dictionary<string, string>();
        string field = string.Empty;
        string[] lines = Yaml().Split('\n');
        for (int i = 1; i < lines.Length; i++)
        {
            string code = lines[i];
            int hash = code.IndexOf('#', StringComparison.Ordinal);
            if (hash >= 0)
            {
                code = code[..hash];
            }

            code = code.TrimEnd();
            int colon = code.IndexOf(':', StringComparison.Ordinal);
            if (colon < 0)
            {
                continue;
            }

            string name = code[..colon].Trim();
            string value = code[(colon + 1)..].Trim();
            if (code.StartsWith("    ", StringComparison.Ordinal))
            {
                flat[field + "." + name] = value;
            }
            else if (value.Length != 0)
            {
                flat[name] = value;
            }
            else
            {
                field = name;
            }
        }

        return flat;
    }

    private void Mark(Dictionary<string, string> before, string origin)
    {
        foreach (KeyValuePair<string, string> pair in Flat())
        {
            if (before.TryGetValue(pair.Key, out string? old) && old == pair.Value)
            {
                continue;
            }

            string key = pair.Key.EndsWith("_sd", StringComparison.Ordinal) ? pair.Key[..^3] : pair.Key;
            origins[key] = origin;
        }
    }

    private void Free()
    {
        void* pointer = block;
        block = null;
        if (pointer != null)
        {
            NativeMemory.AlignedFree(pointer);
        }
    }
}
