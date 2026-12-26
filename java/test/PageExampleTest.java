import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;

/** The example of java/README.md runs and prints the text that follows it. */
public class PageExampleTest {
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        Check.ok(page.contains("<!-- user-page -->"), "no page mark");
        var code = Pattern.compile("```java\n(// example\n.*?)```", Pattern.DOTALL).matcher(page);
        Check.ok(code.find(), "no example");
        var expected = Pattern.compile("```text\n(.*?)```", Pattern.DOTALL).matcher(page);
        Check.ok(expected.find(), "no output block");
        Path dir = Files.createTempDirectory("machdesign-example");
        Path file = dir.resolve("Example.java");
        Files.writeString(file, code.group(1));
        var run = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.machdesign.library=" + System.getProperty("ricemath.machdesign.library"),
            "-cp", System.getProperty("java.class.path"), file.toString()).redirectErrorStream(true).start();
        String out = new String(run.getInputStream().readAllBytes());
        Check.ok(run.waitFor() == 0, "example failed:\n" + out);
        Check.ok(out.equals(expected.group(1)), "output differs:\n" + out + "\nexpected:\n" + expected.group(1));
        Files.delete(file);
        Files.delete(dir);
        System.out.println("page example: output matches");
    }
}
