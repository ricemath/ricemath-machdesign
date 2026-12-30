import com.ricemath.machdesign.kotlin.Machdesign
import com.ricemath.machdesign.kotlin.MachdesignException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import java.nio.file.Files
import java.nio.file.Path

/** A failed check is an exception: the program then ends with a non-zero exit code. */
fun check(condition: Boolean, message: () -> String) {
    if (!condition) {
        throw IllegalStateException(message())
    }
}

fun camel(name: String): String =
    name.split("_").mapIndexed { i, p -> if (i == 0) p else p.replaceFirstChar { it.uppercase() } }
        .joinToString("")

fun headerNames(): List<String> {
    val names = Files.readAllLines(Path.of("capi/include/ricemath_machdesign.h"))
        .mapNotNull { Regex("^int32_t rm_machdesign_(\\w+)\\(").find(it)?.groupValues?.get(1) }
    check(names.isNotEmpty()) { "no function name found in the C header" }
    return names
}

fun wrapperMethods(): List<Method> =
    Machdesign.javaClass.methods.filter { !it.name.contains('$') && it.declaringClass == Machdesign.javaClass }

/** Each call of the C header has a wrapper, or a line with its reason in the list of open calls. */
fun coverage() {
    val names = headerNames()
    val methods = wrapperMethods().map { it.name }.toSet()
    val open = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv")).filter { it.isNotBlank() }
        .associate { line ->
            val f = line.split("\t")
            check(f.size == 2 && f[1].isNotBlank()) { "a line of not-in-this-package.tsv has no reason: $line" }
            f[0] to f[1]
        }
    var plain = 0
    var uncertain = 0
    for (name in names) {
        if (name.endsWith("_u") || name.endsWith("_propagate")) {
            continue
        }
        if (name in open) {
            check(camel(name) !in methods) { "$name has a wrapper and a line in not-in-this-package.tsv" }
            println("open: $name: ${open[name]}")
            continue
        }
        check(camel(name) in methods) { "no wrapper and no line in not-in-this-package.tsv for $name" }
        plain++
        if (names.contains(name + "_u")) {
            check(names.contains(name + "_propagate")) { "$name: _u without _propagate" }
            check(camel(name) + "U" in methods) { "no U form for $name" }
            check(camel(name) + "Propagate" in methods) { "no Propagate form for $name" }
            uncertain++
        }
    }
    for (name in names.filter { it.endsWith("_u") }) {
        check(name.removeSuffix("_u") in names) { "_u without a plain call: $name" }
    }
    check(plain > 0 && uncertain > 0) { "nothing was checked" }
    println("coverage: $plain calls, $uncertain with uncertain forms, ${open.size} open")
}

fun findMethod(name: String, count: Int): Method? =
    wrapperMethods().firstOrNull { m ->
        m.name == camel(name) && m.parameterCount == count && m.parameterTypes.all { it == Double::class.javaPrimitiveType }
    }

/** The reference rows of the tsv files of tests/data, the same data and the same tolerance as the Java replay. */
fun replay() {
    var rows = 0
    val skipped = sortedSetOf<String>()
    Files.list(Path.of("tests/data")).use { files ->
        for (file in files.filter { it.toString().endsWith(".tsv") }.sorted().toList()) {
            for (line in Files.readAllLines(file)) {
                val f = line.split("\t")
                if (f.size < 3 || line.startsWith("#")) {
                    continue
                }
                val name = f[0].replace(Regex("\\d+$"), "")
                val m = findMethod(name, f[1].split(",").size)
                if (m == null) {
                    skipped.add("$name: no call with only number arguments")
                    continue
                }
                compare(f[0], m, f[1], f[2])
                rows++
            }
        }
    }
    check(rows > 0) { "no reference row matched a function" }
    skipped.forEach { println("no replay data: $it") }
    println("replay: $rows reference rows (double; the package has no float form)")
}

fun compare(row: String, m: Method, inputs: String, expected: String) {
    val args = inputs.split(",").map { it.toDouble() }.toTypedArray<Any>()
    val r = m.invoke(Machdesign, *args)
    val got: DoubleArray = if (r is Double) {
        doubleArrayOf(r)
    } else {
        r.javaClass.recordComponents.map { (it.accessor.invoke(r) as? Double) ?: Double.NaN }.toDoubleArray()
    }
    val want = expected.split(",")
    check(got.size >= want.size) { "$row: ${got.size} outputs, ${want.size} expected" }
    for (i in want.indices) {
        val w = want[i].toDouble()
        check(Math.abs(got[i] - w) <= 1e-9 * Math.max(Math.abs(w), 1e-12)) { "$row[$i]: ${got[i]} vs $w" }
    }
}

/** A bad argument throws a MachdesignException with the kind and the argument. */
fun errors() {
    val e = runCatching { Machdesign.boltTorque(0.2, 0.01, -1.0) }.exceptionOrNull()
    if (e !is MachdesignException) {
        throw IllegalStateException("no MachdesignException: $e")
    }
    check(e.kind() == "OutOfRange" && e.argument() == "force") { "wrong error: ${e.kind()} ${e.argument()}" }
    val n = runCatching { Machdesign.boltTorque(Double.NaN, 0.01, 1.0) }.exceptionOrNull()
    check(n is MachdesignException && n.kind() == "NotFinite") { "NaN gives: $n" }
    println("errors: ok")
}

/** The page has the example with its output, the table with a line for each wrapper, and no mark of a page in preparation. */
fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check(!text.contains("package: in preparation")) { "the page is still in preparation" }
    check(Regex("```kotlin\n// example\n").containsMatchIn(text)) { "no example" }
    check(Regex("```text\n").containsMatchIn(text)) { "no output block" }
    val table = text.substringAfter("<!-- functions: start -->").substringBefore("<!-- functions: end -->")
    for (m in wrapperMethods()) {
        val base = m.name.removeSuffix("Propagate").let { if (it == m.name) it.removeSuffix("U") else it }
        check(table.contains("`${m.name}`") || table.contains("`$base`")) { "no table line for ${m.name}" }
    }
    for (name in headerNames().filter { it.endsWith("_batch") || it.contains("bulk") }) {
        check(table.contains("`${camel(name)}`")) { "no table line for $name" }
    }
    println("page: ok")
}

fun main(args: Array<String>) {
    when (args.singleOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("give one test name: coverage, replay, errors or page")
    }
}
