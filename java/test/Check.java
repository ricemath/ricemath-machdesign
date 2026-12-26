import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Small helpers of the test programs. A failed check ends the program with a message and exit code 1. */
final class Check {
    private Check() {
    }

    static void ok(boolean condition, String message) {
        if (!condition) {
            System.err.println("FAIL " + message);
            System.exit(1);
        }
    }

    static List<String> lines(String file) throws Exception {
        return Files.readAllLines(Path.of(file));
    }

    /** Names of the calls in the C header; fails when none is found. */
    static List<String> headerNames() throws Exception {
        var names = new java.util.ArrayList<String>();
        var pattern = java.util.regex.Pattern.compile("^int32_t rm_machdesign_(\\w+)\\(");
        for (String line : lines("capi/include/ricemath_machdesign.h")) {
            var m = pattern.matcher(line);
            if (m.find()) {
                names.add(m.group(1));
            }
        }
        ok(!names.isEmpty(), "no function name found in the C header");
        return names;
    }

    static String camel(String name) {
        var out = new StringBuilder();
        for (String part : name.split("_")) {
            out.append(out.length() == 0 ? part : Character.toUpperCase(part.charAt(0)) + part.substring(1));
        }
        return out.toString();
    }
}
