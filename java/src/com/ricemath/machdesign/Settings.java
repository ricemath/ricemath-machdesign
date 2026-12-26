package com.ricemath.machdesign;

import com.ricemath.machdesign.Types.Measured;
import com.ricemath.machdesign.Types.SettingInfo;
import java.io.IOException;
import java.lang.foreign.AddressLayout;
import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.atomic.AtomicReference;

/**
 * The settings of the library: a value and a standard deviation for each constant of a paper. The parser of config
 * text is the one of the C library. A new object holds the default settings.
 */
public final class Settings {
    private static final AddressLayout P = ValueLayout.ADDRESS;
    private static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    private static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    private static final AtomicReference<Settings> DEFAULT = new AtomicReference<>();
    private byte[] bytes;

    /** Make the default settings. */
    public Settings() {
        long size = Native.callSize("settings_size");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment block = arena.allocate(size, 16);
            MemorySegment detail = arena.allocate(56, 8);
            Native.settingsCall("settings_default", List.of(P, P), List.of(block, detail), arena, detail);
            bytes = block.toArray(ValueLayout.JAVA_BYTE);
        }
    }

    /**
     * Apply the section {@code machdesign} of a {@code .yml} text to the default settings.
     *
     * @param text the text
     * @return new settings
     */
    public static Settings fromYaml(String text) {
        Settings s = new Settings();
        s.applyYaml(text);
        return s;
    }

    /**
     * Apply the text of a {@code .env} file to the default settings.
     *
     * @param text the text
     * @return new settings
     */
    public static Settings fromEnvText(String text) {
        Settings s = new Settings();
        s.applyEnvText(text);
        return s;
    }

    /**
     * Read a {@code .yml} file and apply it to the default settings.
     *
     * @param file the file
     * @return new settings
     * @throws IOException when the file cannot be read
     */
    public static Settings fromFile(Path file) throws IOException {
        return fromYaml(Files.readString(file));
    }

    /**
     * Apply the variables {@code RICEMATH_MACHDESIGN_*} to the default settings.
     *
     * @param environment the variables, for example {@code System.getenv()}
     * @return new settings
     */
    public static Settings fromEnvironment(Map<String, String> environment) {
        Settings s = new Settings();
        s.applyEnvironment(environment);
        return s;
    }

    /**
     * Set the settings that the calls use when no settings argument is given.
     *
     * @param settings the settings (copied), or null to use the library defaults again
     */
    public static void setDefault(Settings settings) {
        DEFAULT.set(settings == null ? null : settings.copy());
    }

    /**
     * Gives a value of this object.
     *
     * @return the settings that were given to {@link #setDefault}, or null when none
     */
    public static Settings getDefault() {
        return DEFAULT.get();
    }

    /**
     * Gives a value of this object.
     *
     * @return a copy of these settings
     */
    public synchronized Settings copy() {
        Settings s = new Settings();
        s.bytes = bytes.clone();
        return s;
    }

    // Run `call` with a copy of the block in the memory of the call; keep the changes when `change` is true.
    private synchronized <T> T run(boolean change, Body<T> call) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment block = arena.allocate(bytes.length, 16);
            MemorySegment.copy(MemorySegment.ofArray(bytes), 0, block, 0, bytes.length);
            MemorySegment detail = arena.allocate(56, 8);
            T result = call.run(arena, block, detail);
            if (change) {
                bytes = block.toArray(ValueLayout.JAVA_BYTE);
            }
            return result;
        }
    }

    @FunctionalInterface
    private interface Body<T> {
        T run(Arena arena, MemorySegment block, MemorySegment detail);
    }

    // The memory of the settings for a call of a function.
    synchronized MemorySegment segment(Arena arena) {
        MemorySegment block = arena.allocate(bytes.length, 16);
        MemorySegment.copy(MemorySegment.ofArray(bytes), 0, block, 0, bytes.length);
        return block;
    }

    private long text(String name, boolean change, String text) {
        return run(change, (arena, block, detail) -> {
            MemorySegment t = Native.utf8(arena, text, "text");
            MemorySegment applied = arena.allocate(8, 8);
            Native.settingsCall("settings_" + name, List.of(P, P, L, P, P),
                List.of(block, t, t.byteSize(), applied, detail), arena, detail);
            return applied.get(L, 0);
        });
    }

    /**
     * Apply the section {@code machdesign} of a {@code .yml} text.
     *
     * @param text the text
     * @return the number of lines applied
     */
    public long applyYaml(String text) {
        return text("apply_yaml", true, text);
    }

    /**
     * Apply the text of a {@code .env} file.
     *
     * @param text the text
     * @return the number of lines applied
     */
    public long applyEnvText(String text) {
        return text("apply_env_text", true, text);
    }

    /**
     * Apply the variables {@code RICEMATH_MACHDESIGN_*} of a map; other names are ignored.
     *
     * @param environment the variables, for example {@code System.getenv()}
     * @return the number of variables used
     */
    public int applyEnvironment(Map<String, String> environment) {
        return run(true, (arena, block, detail) -> {
            int used = 0;
            for (Map.Entry<String, String> e : environment.entrySet()) {
                MemorySegment name = Native.utf8(arena, e.getKey(), "name");
                MemorySegment value = Native.utf8(arena, e.getValue(), "value");
                MemorySegment flag = arena.allocate(4, 4);
                Native.settingsCall("settings_apply_env_var", List.of(P, P, L, P, L, P, P),
                    List.of(block, name, name.byteSize(), value, value.byteSize(), flag, detail), arena, detail);
                used += flag.get(ValueLayout.JAVA_INT, 0);
            }
            return used;
        });
    }

    /**
     * Read a setting. A key is {@code name}, {@code field.coefficient}, or the same with {@code _sd}.
     *
     * @param key the key
     * @return the value and the standard deviation
     */
    public Measured get(String key) {
        return run(false, (arena, block, detail) -> {
            MemorySegment k = Native.utf8(arena, key, "key");
            MemorySegment out = arena.allocate(16, 8);
            Native.settingsCall("settings_get", List.of(P, P, L, P, P), List.of(block, k, k.byteSize(), out, detail),
                arena, detail);
            return new Measured(out.get(D, 0), out.get(D, 8));
        });
    }

    /**
     * Set a value; the standard deviation is 0.
     *
     * @param key the key
     * @param value the value
     * @return this
     */
    public Settings set(String key, double value) {
        return set(key, value, 0.0);
    }

    /**
     * Set a value and a standard deviation.
     *
     * @param key the key
     * @param value the value
     * @param stdDev the standard deviation
     * @return this
     */
    public Settings set(String key, double value, double stdDev) {
        run(true, (arena, block, detail) -> {
            MemorySegment k = Native.utf8(arena, key, "key");
            Native.settingsCall("settings_set", List.<MemoryLayout>of(P, P, L, D, D, P),
                List.of(block, k, k.byteSize(), value, stdDev, detail), arena, detail);
            return null;
        });
        return this;
    }

    /**
     * Set a key to the exact fraction num/den.
     *
     * @param key the key
     * @param num the numerator
     * @param den the denominator
     * @return this
     */
    public Settings setFraction(String key, long num, long den) {
        run(true, (arena, block, detail) -> {
            MemorySegment k = Native.utf8(arena, key, "key");
            Native.settingsCall("settings_set_fraction", List.<MemoryLayout>of(P, P, L, L, L, P),
                List.of(block, k, k.byteSize(), num, den, detail), arena, detail);
            return null;
        });
        return this;
    }

    /**
     * Select a named set for a set field.
     *
     * @param key the field
     * @param setKey the name of the set
     * @return this
     */
    public Settings setNamed(String key, String setKey) {
        run(true, (arena, block, detail) -> {
            MemorySegment k = Native.utf8(arena, key, "key");
            MemorySegment n = Native.utf8(arena, setKey, "setKey");
            Native.settingsCall("settings_set_named", List.<MemoryLayout>of(P, P, L, P, L, P),
                List.of(block, k, k.byteSize(), n, n.byteSize(), detail), arena, detail);
            return null;
        });
        return this;
    }

    /** Check that all settings are finite and in range. */
    public void validate() {
        run(false, (arena, block, detail) -> {
            Native.settingsCall("settings_validate", List.of(P, P), List.of(block, detail), arena, detail);
            return null;
        });
    }

    /**
     * Gives a value of this object.
     *
     * @return the settings as config text (YAML)
     */
    public String yaml() {
        return run(false, (arena, block, detail) -> {
            MemorySegment need = arena.allocate(8, 8);
            Native.settingsCall("settings_yaml", List.of(P, P, L, P, P),
                List.of(block, MemorySegment.NULL, 0L, need, detail), arena, detail);
            long n = need.get(L, 0);
            MemorySegment buffer = arena.allocate(Math.max(n, 1), 1);
            Native.settingsCall("settings_yaml", List.of(P, P, L, P, P), List.of(block, buffer, n, need, detail), arena,
                detail);
            return Native.text(buffer, n);
        });
    }

    /**
     * Gives a value of this object.
     *
     * @return the fingerprint (FNV-1a, 64 bit) of the settings text
     */
    public long fingerprint() {
        return run(false, (arena, block, detail) -> {
            MemorySegment out = arena.allocate(8, 8);
            Native.settingsCall("settings_fingerprint", List.of(P, P, P), List.of(block, out, detail), arena, detail);
            return out.get(L, 0);
        });
    }

    /**
     * Gives a value of this object.
     *
     * @return the description of each setting: key, unit, citation, locator and text
     */
    public static List<SettingInfo> info() {
        long count = Native.callSize("settings_info_count");
        List<SettingInfo> list = new ArrayList<>();
        for (long i = 0; i < count; i++) {
            long index = i;
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment out = arena.allocate(88, 8);
                MemorySegment detail = arena.allocate(56, 8);
                Native.settingsCall("settings_info", List.of(L, P, P), List.of(index, out, detail), arena, detail);
                list.add(new SettingInfo(Native.text(out.get(P, 0), out.get(L, 8)),
                    Native.text(out.get(P, 16), out.get(L, 24)), Native.text(out.get(P, 32), out.get(L, 40)),
                    Native.text(out.get(P, 48), out.get(L, 56)), Native.text(out.get(P, 64), out.get(L, 72)),
                    out.get(ValueLayout.JAVA_INT, 80) != 0));
            }
        }
        return list;
    }

    /**
     * Describe each setting in one line: key, value, standard deviation, unit, citation.
     *
     * @return the lines, joined with line feeds
     */
    public String describe() {
        StringBuilder out = new StringBuilder();
        for (SettingInfo i : info()) {
            out.append(i.key());
            try {
                Measured m = get(i.key());
                out.append(" = ").append(m.value()).append(" +- ").append(m.stdDev());
            } catch (MachdesignException e) {
                out.append(" (a group of settings)");
            }
            out.append(' ').append(i.unit()).append(" (").append(i.citation()).append(")\n");
        }
        return out.toString();
    }
}
