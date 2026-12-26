import com.ricemath.machdesign.Machdesign;
import com.ricemath.machdesign.MachdesignException;
import com.ricemath.machdesign.Settings;
import com.ricemath.machdesign.Types.Measured;
import java.nio.file.Files;
import java.util.Map;

/** The config cases of spec/config_cases.tsv, and the calls to get, set, files, variables, the default and YAML. */
public class SettingsTest {
    static String unescape(String s) {
        return s.replace("\\n", "\n").replace("\\r", "\r").replace("\\t", "\t");
    }

    public static void main(String[] args) throws Exception {
        int cases = 0;
        for (String line : Check.lines("spec/config_cases.tsv")) {
            if (line.isEmpty() || line.startsWith("#") || line.startsWith("id\t")) {
                continue;
            }
            String[] f = line.split("\t", -1);
            String text = unescape(f[2]);
            String[] expect = f[3].split(" ");
            Settings s = new Settings();
            try {
                long applied = f[1].equals("yaml") ? s.applyYaml(text) : s.applyEnvText(text);
                Check.ok(expect[0].equals("ok") && applied == Long.parseLong(expect[1]), f[0] + ": ok " + applied);
            } catch (MachdesignException e) {
                Check.ok(expect[0].equals("error") && e.kind().equals("Config" + expect[1])
                    && e.line() == Integer.parseInt(expect[2]) && e.start() < e.end(), f[0] + ": " + e);
            }
            if (f.length > 4) {
                for (String check : f[4].split(";")) {
                    if (check.isEmpty()) {
                        continue;
                    }
                    String[] kv = check.split("=");
                    String[] vals = kv[1].split(" ");
                    Measured m = s.get(kv[0]);
                    Check.ok(m.value() == Double.parseDouble(vals[0]) && m.stdDev() == Double.parseDouble(vals[1]),
                        f[0] + ": " + check + " got " + m);
                }
            }
            cases++;
        }
        Check.ok(cases > 0, "no config case");

        Settings s = new Settings();
        long before = s.fingerprint();
        s.set("constants.gravitational_constant", 6.7e-11, 1e-14);
        Check.ok(s.get("constants.gravitational_constant").stdDev() == 1e-14 && s.fingerprint() != before, "set");
        s.setNamed("constants", "codata2022");
        Check.ok(s.fingerprint() == before, "setNamed");
        s.setFraction("constants.gravitational_constant", 1, 4);
        Check.ok(s.get("constants.gravitational_constant").value() == 0.25, "setFraction");
        Check.ok(Settings.fromYaml(s.yaml()).get("constants.gravitational_constant").value() == 0.25, "yaml round trip");
        Check.ok(s.describe().contains("constants.speed_of_light"), "describe");
        s.validate();

        var file = Files.createTempFile("machdesign", ".yml");
        Files.writeString(file, "machdesign:\n  constants.speed_of_light: 3e8\n");
        Check.ok(Settings.fromFile(file).get("constants.speed_of_light").value() == 3e8, "from file");
        Files.delete(file);
        var env = Settings.fromEnvironment(Map.of("PATH", "/bin", "RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT", "3e8"));
        Check.ok(env.get("constants.speed_of_light").value() == 3e8, "from variables");

        double plain = Machdesign.enduranceLimitEstimate(6e8);
        Check.ok(plain == Machdesign.enduranceLimitEstimateWith(new Settings(), 6e8), "default and settings agree");
        Settings.setDefault(new Settings().set("constants.speed_of_light", 3e8));
        Check.ok(Settings.getDefault() != null && Machdesign.enduranceLimitEstimate(6e8) == plain, "set default");
        Settings.setDefault(null);
        Check.ok(Settings.getDefault() == null, "reset default");
        System.out.println("settings: " + cases + " config cases");
    }
}
