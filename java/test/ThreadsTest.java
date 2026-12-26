import com.ricemath.machdesign.Machdesign;
import com.ricemath.machdesign.Settings;
import java.util.ArrayList;
import java.util.concurrent.atomic.AtomicInteger;

/** Four threads call the library and change their own settings at the same time. */
public class ThreadsTest {
    public static void main(String[] args) throws Exception {
        double want = Machdesign.vonMisesStress(80e6, -20e6, 30e6, 25e6, -10e6, 15e6);
        var failures = new AtomicInteger();
        var threads = new ArrayList<Thread>();
        for (int t = 0; t < 4; t++) {
            final int id = t;
            threads.add(new Thread(() -> {
                Settings s = new Settings();
                for (int i = 0; i < 2000; i++) {
                    s.set("constants.speed_of_light", 3e8 + id);
                    if (Machdesign.vonMisesStress(80e6, -20e6, 30e6, 25e6, -10e6, 15e6) != want
                        || s.get("constants.speed_of_light").value() != 3e8 + id) {
                        failures.incrementAndGet();
                    }
                }
            }));
        }
        for (Thread t : threads) {
            t.start();
        }
        for (Thread t : threads) {
            t.join();
        }
        Check.ok(failures.get() == 0, failures + " wrong results");
        System.out.println("threads: 4 threads, 8000 calls");
    }
}
