import com.ricemath.machdesign.Machdesign;
import java.lang.reflect.Modifier;
import java.util.Arrays;

/** Each call of the C header has a static method, and each call with `_u` and `_propagate` has both forms. */
public class CoverageTest {
    public static void main(String[] args) throws Exception {
        var names = Check.headerNames();
        var methods = Arrays.stream(Machdesign.class.getDeclaredMethods())
            .filter(m -> Modifier.isPublic(m.getModifiers()) && Modifier.isStatic(m.getModifiers()))
            .map(java.lang.reflect.Method::getName).collect(java.util.stream.Collectors.toSet());
        int plain = 0;
        int uncertain = 0;
        for (String name : names) {
            if (name.startsWith("settings_") || name.endsWith("_u") || name.endsWith("_propagate")) {
                continue;
            }
            if (Machdesign.OPEN.containsKey(name)) {
                continue;
            }
            Check.ok(methods.contains(Check.camel(name)), "no method for " + name);
            plain++;
            if (names.contains(name + "_u")) {
                Check.ok(names.contains(name + "_propagate"), name + ": _u without _propagate");
                Check.ok(methods.contains(Check.camel(name) + "U"), "no U form for " + name);
                Check.ok(methods.contains(Check.camel(name) + "Propagate"), "no Propagate form for " + name);
                uncertain++;
            }
        }
        for (String name : names) {
            if (name.endsWith("_u")) {
                Check.ok(names.contains(name.substring(0, name.length() - 2)), "_u without a plain call: " + name);
            }
        }
        Check.ok(plain > 0 && uncertain > 0, "nothing was checked");
        System.out.println("coverage: " + plain + " calls, " + uncertain + " with uncertain forms");
    }
}
