import com.ricemath.machdesign.Machdesign;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

/**
 * Replay of the reference data of tests/data/*.tsv (read in place, the same files as the other languages): each row
 * whose name is a function of the package with only number arguments is called and compared with the reference.
 */
public class ReplayTest {
    public static void main(String[] args) throws Exception {
        int rows = 0;
        var dir = java.nio.file.Path.of("tests/data");
        try (var files = java.nio.file.Files.list(dir)) {
            for (var file : files.filter(f -> f.toString().endsWith(".tsv")).sorted().toList()) {
                for (String line : Check.lines(file.toString())) {
                    String[] f = line.split("\t");
                    if (f.length < 3 || line.startsWith("#")) {
                        continue;
                    }
                    Method m = find(f[0].replaceAll("\\d+$", ""), f[1].split(",").length);
                    if (m != null) {
                        compare(f[0], m, f[1], f[2]);
                        rows++;
                    }
                }
            }
        }
        Check.ok(rows > 0, "no reference row matched a function");
        System.out.println("replay: " + rows + " reference rows");
    }

    static Method find(String name, int count) {
        for (Method m : Machdesign.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers()) && m.getName().equals(Check.camel(name))
                && m.getParameterCount() == count && java.util.Arrays.stream(m.getParameterTypes())
                    .allMatch(t -> t == double.class)) {
                return m;
            }
        }
        return null;
    }

    static void compare(String row, Method m, String inputs, String expected) throws Exception {
        Object[] in = java.util.Arrays.stream(inputs.split(",")).map(Double::valueOf).toArray();
        Object r = m.invoke(null, in);
        double[] got;
        if (r instanceof Double d) {
            got = new double[] {d};
        } else {
            var parts = r.getClass().getRecordComponents();
            got = new double[parts.length];
            for (int i = 0; i < parts.length; i++) {
                Object v = parts[i].getAccessor().invoke(r);
                got[i] = v instanceof Double d ? d : Double.NaN;
            }
        }
        String[] want = expected.split(",");
        Check.ok(got.length >= want.length, row + ": " + got.length + " outputs, " + want.length + " expected");
        for (int i = 0; i < want.length; i++) {
            double w = Double.parseDouble(want[i]);
            Check.ok(Math.abs(got[i] - w) <= 1e-9 * Math.max(Math.abs(w), 1e-12), row + "[" + i + "]: " + got[i] + " vs " + w);
        }
    }
}
