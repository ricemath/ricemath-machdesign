package com.ricemath.machdesign;

import com.ricemath.machdesign.Types.BatchResult;
import com.ricemath.machdesign.Types.Layer;
import com.ricemath.machdesign.Types.Measured;
import com.ricemath.machdesign.Types.Propagated;
import com.ricemath.machdesign.Types.Uncertain;
import com.ricemath.machdesign.Types.Warning;
import com.ricemath.machdesign.Types.Weld;
import java.lang.foreign.AddressLayout;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * The only code that calls the C library. A call is a row of text from the generated class: the kind of each input
 * and output. The row is read once. The package has no code for a single function here.
 */
@SuppressWarnings("restricted")
final class Native {
    private static final String LIBRARY_PROPERTY = "ricemath.machdesign.library";
    private static final String LIBRARY_VARIABLE = "RICEMATH_MACHDESIGN_LIB";
    private static final String LIBRARY_STEM = "ricemath_machdesign_capi";
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    private static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    private static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    private static final AddressLayout P = ValueLayout.ADDRESS;
    private static final long DETAIL = 56;
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final Map<String, String> KINDS = Map.ofEntries(
        Map.entry("1", "NullPointer"), Map.entry("2", "Internal"), Map.entry("3", "BadUtf8"),
        Map.entry("4", "BadArgument"), Map.entry("5", "LengthMismatch"), Map.entry("10", "OutOfRange"),
        Map.entry("11", "NotFinite"), Map.entry("12", "BadSetting"), Map.entry("20", "BadStdDev"),
        Map.entry("21", "BadCorrelation"), Map.entry("22", "Unavailable"), Map.entry("30", "ConfigUnknownKey"),
        Map.entry("31", "ConfigUnknownSet"), Map.entry("32", "ConfigBadNumber"), Map.entry("33", "ConfigOutOfRange"),
        Map.entry("34", "ConfigNegativeStdDev"), Map.entry("35", "ConfigBadSyntax"), Map.entry("36", "ConfigTooDeep"),
        Map.entry("37", "ConfigDuplicateKey"), Map.entry("38", "ConfigDuplicateSection"),
        Map.entry("39", "ConfigNotSupported"), Map.entry("99", "UnknownError"));
    private static SymbolLookup lookup;

    private Native() {
    }

    static String kindName(int code) {
        return KINDS.getOrDefault(Integer.toString(code), "UnknownError");
    }

    static MachdesignException bad(String argument, String reason) {
        return new MachdesignException(4, "BadArgument", argument, reason, 0, 0, 0);
    }

    // Find the library: the property `ricemath.machdesign.library` (a file), else the variable
    // RICEMATH_MACHDESIGN_LIB, else the name in java.library.path, else the copy inside the jar.
    private static synchronized SymbolLookup library() {
        if (lookup == null) {
            String file = System.getProperty(LIBRARY_PROPERTY);
            if (file == null) {
                file = System.getenv(LIBRARY_VARIABLE);
            }
            if (file == null || file.isEmpty()) {
                String name = System.mapLibraryName(LIBRARY_STEM);
                for (String dir : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
                    if (!dir.isEmpty() && Files.isRegularFile(Path.of(dir, name))) {
                        file = Path.of(dir, name).toString();
                        break;
                    }
                }
            }
            if (file == null || file.isEmpty()) {
                file = extractFromJar().toString();
            }
            lookup = SymbolLookup.libraryLookup(Path.of(file), Arena.global());
        }
        return lookup;
    }

    /** The platform name of the jar folder: operating system and architecture, for example linux-x86_64. */
    static String platform(String osName, String archName) {
        String os = osName.toLowerCase(java.util.Locale.ROOT);
        String arch = archName.toLowerCase(java.util.Locale.ROOT);
        String o = os.contains("linux") ? "linux" : os.contains("mac") || os.contains("darwin") ? "macos"
            : os.contains("windows") ? "windows" : os.trim();
        String a = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
            : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch.trim();
        return o + "-" + a;
    }

    /** The error for a platform that the jar does not hold. It names the platform and the property. */
    static IllegalStateException missingPlatform(String platform) {
        return new IllegalStateException("machdesign: the jar has no native library for the platform " + platform
            + "; set -D" + LIBRARY_PROPERTY + "=<library file>");
    }

    // Copy native/<os>-<arch>/<file> from the jar to a private temporary folder; remove it when the program ends.
    private static Path extractFromJar() {
        String platform = platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
        String name = System.mapLibraryName(LIBRARY_STEM);
        String resource = "/native/" + platform + "/" + name;
        try (java.io.InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                throw missingPlatform(platform);
            }
            Path dir = Files.createTempDirectory("ricemath-machdesign");
            Path target = dir.resolve(name);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                try {
                    Files.deleteIfExists(target);
                    Files.deleteIfExists(dir);
                } catch (java.io.IOException e) {
                    target.toFile().deleteOnExit();
                    dir.toFile().deleteOnExit();
                }
            }));
            Files.copy(in, target);
            return target;
        } catch (java.io.IOException e) {
            throw new IllegalStateException("machdesign: cannot write the native library of " + platform, e);
        }
    }

    private static MethodHandle handle(String cName, FunctionDescriptor shape) {
        SymbolLookup lookup = library();
        return HANDLES.computeIfAbsent(cName, n -> LINKER.downcallHandle(
            lookup.find("rm_machdesign_" + n).orElseThrow(() -> new IllegalStateException("no symbol " + n)), shape));
    }

    /** The memory of one call and the call itself; the memory goes back when the call ends. */
    static void invoke(String cName, List<MemoryLayout> shape, List<Object> args, Arena arena, MemorySegment detail) {
        MethodHandle h = handle(cName, FunctionDescriptor.of(I, shape.toArray(new MemoryLayout[0])));
        int status;
        try {
            status = (int) h.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
        check(status, detail);
    }

    static void check(int status, MemorySegment detail) {
        if (status == 0) {
            return;
        }
        String argument = text(detail.get(P, 8), detail.get(L, 16));
        String reason = text(detail.get(P, 24), detail.get(L, 32));
        throw new MachdesignException(status, kindName(status), argument, reason, detail.get(I, 40), detail.get(I, 44),
            detail.get(I, 48));
    }

    static String text(MemorySegment ptr, long len) {
        if (ptr.equals(MemorySegment.NULL)) {
            return null;
        }
        return new String(ptr.reinterpret(len).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
    }

    static MemorySegment utf8(Arena arena, String s, String name) {
        if (s == null) {
            throw bad(name, "not a text");
        }
        return arena.allocateFrom(ValueLayout.JAVA_BYTE, s.getBytes(StandardCharsets.UTF_8));
    }

    static MemorySegment doubles(Arena arena, double[] v, String name) {
        if (v == null) {
            throw bad(name, "not a list");
        }
        return arena.allocateFrom(D, v);
    }

    // ---- the calls --------------------------------------------------------------------------------------------

    /**
     * Call a plain function. {@code ins} and {@code outs} are rows of {@code kind:name}. The result is one object
     * for each output: Double, Boolean, Integer or a list of names (kind U), or a BatchResult for a batch call.
     */
    static Object[] call(String name, String ins, String outs, Object... args) {
        boolean batch = name.endsWith("_batch");
        String[] in = ins.isEmpty() ? new String[0] : ins.split(" ");
        String[] out = outs.isEmpty() ? new String[0] : outs.split(" ");
        try (Arena arena = Arena.ofConfined()) {
            List<MemoryLayout> shape = new ArrayList<>();
            List<Object> values = new ArrayList<>();
            List<String> optional = new ArrayList<>();
            long len = -1;
            for (int i = 0; i < in.length; i++) {
                char kind = in[i].charAt(0);
                String key = in[i].substring(2);
                Object v = args[i];
                if (v == null && kind != 'o') {
                    throw bad(key, "missing argument");
                }
                switch (kind) {
                    case 'd' -> add(shape, values, D, v);
                    case 'i' -> add(shape, values, I, v);
                    case 'l' -> add(shape, values, L, v);
                    case 't' -> {
                        MemorySegment s = utf8(arena, (String) v, key);
                        add(shape, values, P, s);
                        add(shape, values, L, s.byteSize());
                    }
                    case 's' -> add(shape, values, P, ((Settings) v).segment(arena));
                    case 'o' -> {
                        optional.add(key);
                        add(shape, values, P, v == null ? MemorySegment.NULL : arena.allocateFrom(D, (Double) v));
                    }
                    case 'a' -> {
                        double[] a = (double[]) v;
                        add(shape, values, P, doubles(arena, a, key));
                        add(shape, values, L, (long) a.length);
                    }
                    case 'q' -> {
                        double[] a = (double[]) v;
                        if (len >= 0 && len != a.length) {
                            throw new MachdesignException(5, "LengthMismatch", key, "lists differ in length", 0, 0, 0);
                        }
                        len = a.length;
                        add(shape, values, P, doubles(arena, a, key));
                    }
                    case 'L' -> {
                        Layer[] layers = (Layer[]) v;
                        double[] t = new double[layers.length];
                        double[] e = new double[layers.length];
                        for (int k = 0; k < layers.length; k++) {
                            t[k] = layers[k].thickness();
                            e[k] = layers[k].modulus();
                        }
                        add(shape, values, P, doubles(arena, t, key));
                        add(shape, values, P, doubles(arena, e, key));
                        add(shape, values, L, (long) layers.length);
                    }
                    case 'w' -> {
                        Weld[] welds = (Weld[]) v;
                        double[] flat = new double[welds.length * 5];
                        for (int k = 0; k < welds.length; k++) {
                            Weld w = welds[k];
                            System.arraycopy(new double[] {w.x1(), w.y1(), w.x2(), w.y2(), w.leg()}, 0, flat, k * 5, 5);
                        }
                        add(shape, values, P, doubles(arena, flat, key));
                        add(shape, values, L, (long) welds.length);
                    }
                    default -> throw new IllegalStateException("input kind " + kind);
                }
            }
            MemorySegment detail = arena.allocate(DETAIL, 8);
            if (batch) {
                long n = Math.max(len, 0);
                MemorySegment data = arena.allocate(Math.max(n, 1) * 8, 8);
                MemorySegment index = arena.allocate(8, 8);
                MemorySegment status = arena.allocate(4, 4);
                add(shape, values, L, n);
                add(shape, values, P, data);
                add(shape, values, L, n);
                add(shape, values, P, index);
                add(shape, values, P, status);
                add(shape, values, P, detail);
                invoke(name, shape, values, arena, detail);
                int code = status.get(I, 0);
                double[] result = data.asSlice(0, n * 8).toArray(D);
                return new Object[] {new BatchResult(result, code == 0 ? -1 : (int) index.get(L, 0),
                    code == 0 ? null : kindName(code))};
            }
            MemorySegment[] slots = new MemorySegment[out.length];
            for (int i = 0; i < out.length; i++) {
                slots[i] = arena.allocate(out[i].charAt(0) == 'U' ? 4L * Math.max(optional.size(), 1) : 8, 8);
                add(shape, values, P, slots[i]);
            }
            add(shape, values, P, detail);
            invoke(name, shape, values, arena, detail);
            Object[] result = new Object[out.length];
            for (int i = 0; i < out.length; i++) {
                switch (out[i].charAt(0)) {
                    case 'D' -> result[i] = slots[i].get(D, 0);
                    case 'F' -> result[i] = slots[i].get(I, 0) != 0;
                    case 'I' -> result[i] = slots[i].get(I, 0);
                    default -> {
                        List<String> used = new ArrayList<>();
                        for (int k = 0; k < optional.size(); k++) {
                            if (slots[i].get(I, 4L * k) != 0) {
                                used.add(optional.get(k));
                            }
                        }
                        result[i] = List.copyOf(used);
                    }
                }
            }
            return result;
        }
    }

    private static void add(List<MemoryLayout> shape, List<Object> values, MemoryLayout layout, Object v) {
        shape.add(layout);
        values.add(v);
    }

    private static Uncertain readUncertain(MemorySegment p) {
        int kind = p.get(I, 16);
        Warning w = kind == 0 ? null
            : new Warning(kind == 1 ? "NearLimit" : kind == 2 ? "OutsideCalibration" : "Unknown",
                text(p.get(P, 24), p.get(L, 32)));
        return new Uncertain(p.get(D, 0), p.get(D, 8), w);
    }

    /** The {@code _u} form: one value and one standard deviation for each input. */
    static Uncertain uncertain(String name, Measured[] inputs) {
        try (Arena arena = Arena.ofConfined()) {
            double[] flat = new double[inputs.length * 2];
            for (int i = 0; i < inputs.length; i++) {
                if (inputs[i] == null) {
                    throw bad("inputs", "missing argument");
                }
                flat[2 * i] = inputs[i].value();
                flat[2 * i + 1] = inputs[i].stdDev();
            }
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(DETAIL, 8);
            invoke(name + "_u", List.of(P, P, P), List.of(doubles(arena, flat, "inputs"), out, detail), arena, detail);
            return readUncertain(out);
        }
    }

    /** The {@code _propagate} form; a null correlation is the identity. */
    static Propagated propagate(String name, Measured[] inputs, double[][] correlation) {
        int n = inputs.length;
        try (Arena arena = Arena.ofConfined()) {
            double[] v = new double[n];
            double[] s = new double[n];
            double[] c = new double[n * n];
            for (int i = 0; i < n; i++) {
                if (inputs[i] == null) {
                    throw bad("inputs", "missing argument");
                }
                v[i] = inputs[i].value();
                s[i] = inputs[i].stdDev();
                c[i * n + i] = 1.0;
            }
            if (correlation != null) {
                if (correlation.length != n) {
                    throw bad("correlation", "expected " + n + " rows");
                }
                for (int i = 0; i < n; i++) {
                    if (correlation[i] == null || correlation[i].length != n) {
                        throw bad("correlation", "expected " + n + " entries in each row");
                    }
                    System.arraycopy(correlation[i], 0, c, i * n, n);
                }
            }
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment grad = arena.allocate(Math.max(n, 1) * 8L, 8);
            MemorySegment detail = arena.allocate(DETAIL, 8);
            invoke(name + "_propagate", List.of(P, P, P, P, P, P),
                List.of(doubles(arena, v, "inputs"), doubles(arena, s, "inputs"), doubles(arena, c, "correlation"), out,
                    grad, detail), arena, detail);
            Uncertain u = readUncertain(out);
            return new Propagated(u.value(), u.stdDev(), u.warning(), grad.asSlice(0, n * 8L).toArray(D));
        }
    }

    static long callSize(String name) {
        try {
            SymbolLookup lib = library();
            return (long) HANDLES.computeIfAbsent(name, n -> LINKER.downcallHandle(
                lib.find("rm_machdesign_" + n).orElseThrow(), FunctionDescriptor.of(L))).invoke();
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    /** Call a settings function: {@code shape} holds the layouts of the arguments, the detail is last. */
    static void settingsCall(String name, List<MemoryLayout> shape, List<Object> args, Arena arena, MemorySegment detail) {
        invoke(name, shape, args, arena, detail);
    }
}
