import com.ricemath.machdesign.Machdesign;
import com.ricemath.machdesign.MachdesignException;
import com.ricemath.machdesign.Settings;
import com.ricemath.machdesign.Types.BatchResult;
import com.ricemath.machdesign.Types.Layer;
import com.ricemath.machdesign.Types.Weld;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

/** One invalid input for each function (NaN in each number): a MachdesignException, or a first bad batch element. */
public class ErrorsTest {
    static Object invalid(Class<?> t) {
        if (t == double.class || t == Double.class) {
            return Double.NaN;
        }
        if (t == int.class) {
            return 0;
        }
        if (t == long.class) {
            return 0L;
        }
        if (t == String.class) {
            return "";
        }
        if (t == Settings.class) {
            return new Settings();
        }
        if (t == double[].class) {
            return new double[] {Double.NaN};
        }
        if (t == Layer[].class) {
            return new Layer[] {new Layer(Double.NaN, Double.NaN)};
        }
        if (t == Weld[].class) {
            return new Weld[] {new Weld(Double.NaN, 0, 1, 0, Double.NaN)};
        }
        throw new IllegalStateException("type " + t);
    }

    public static void main(String[] args) throws Exception {
        int count = 0;
        for (Method m : Machdesign.class.getDeclaredMethods()) {
            if (!Modifier.isPublic(m.getModifiers()) || !Modifier.isStatic(m.getModifiers())
                || m.getName().endsWith("U") || m.getName().endsWith("Propagate")) {
                continue;
            }
            Object[] in = new Object[m.getParameterCount()];
            for (int i = 0; i < in.length; i++) {
                in[i] = invalid(m.getParameterTypes()[i]);
            }
            try {
                Object r = m.invoke(null, in);
                Check.ok(r instanceof BatchResult b && b.firstBadIndex() == 0, m.getName() + " accepted NaN");
            } catch (InvocationTargetException e) {
                Check.ok(e.getCause() instanceof MachdesignException x && x.kind() != null,
                    m.getName() + " threw " + e.getCause());
            }
            count++;
        }
        Check.ok(count > 0, "no method found");
        var e = org(() -> Machdesign.boltTorque(0.2, 0.01, -1.0));
        Check.ok(e.kind().equals("OutOfRange") && "force".equals(e.argument()) && e.reason() != null, "kind " + e);
        e = org(() -> Machdesign.vonMisesStress(Double.NaN, 0, 0, 0, 0, 0));
        Check.ok(e.kind().equals("NotFinite") && e.code() == 11, "NaN " + e);
        e = org(() -> Machdesign.boltTorque(0.2, 0.01, 1.0, 2.0 > 1 ? null : 0.0));
        Check.ok(e != null, "unreachable");
        e = org(() -> Machdesign.boltTorqueBatch(new double[] {1}, new double[] {1, 2}, new double[] {1}));
        Check.ok(e.kind().equals("LengthMismatch"), "batch length " + e);
        System.out.println("errors: " + count + " functions with an invalid input");
    }

    interface Call {
        void run();
    }

    static MachdesignException org(Call c) {
        try {
            c.run();
        } catch (MachdesignException e) {
            return e;
        }
        throw new AssertionError("no error");
    }
}
