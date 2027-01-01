import com.ricemath.sht.ErrorKind
import com.ricemath.sht.Grid
import com.ricemath.sht.ShtException
import com.ricemath.sht.kotlin.analysis
import com.ricemath.sht.kotlin.equalAreaRings
import com.ricemath.sht.kotlin.gaussLegendreRings
import com.ricemath.sht.kotlin.legendreColumn
import com.ricemath.sht.kotlin.legendreValue
import com.ricemath.sht.kotlin.polar
import com.ricemath.sht.kotlin.powerSpectrum
import com.ricemath.sht.kotlin.ringWeights
import com.ricemath.sht.kotlin.rotate
import com.ricemath.sht.kotlin.spinValue
import com.ricemath.sht.kotlin.synthesis
import com.ricemath.sht.kotlin.synthesisAt
import com.ricemath.sht.kotlin.synthesisU
import com.ricemath.sht.kotlin.wignerD
import java.io.File
import java.lang.reflect.Modifier
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.ulp

private fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(name: String): String {
    val parts = name.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun snake(name: String): String =
    name.replace(Regex("(?<=[a-z])([A-Z0-9])")) { "_" + it.value }.lowercase()

private val wrapper: Class<*> = Class.forName("com.ricemath.sht.kotlin.ShtKt")

/** Public wrapper functions: name and "takes a float", one entry for each overload. */
private fun wrapped(): List<Pair<String, Boolean>> =
    wrapper.declaredMethods
        .filter { Modifier.isPublic(it.modifiers) && !it.name.contains('$') }
        .map { m ->
            m.name to m.parameterTypes.any {
                it == Float::class.javaPrimitiveType || it == FloatArray::class.java
            }
        }

private fun headerNames(): List<String> {
    val text = File("capi/include/ricemath_sht.h").readText()
    return Regex("int32_t rm_sht_(\\w+)\\(").findAll(text).map { it.groupValues[1] }.toList()
}

private fun missingNames(): Map<String, String> =
    File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.associate {
        val cells = it.split("\t")
        check(cells.size == 2 && cells[1].isNotBlank(), "not-in-this-package.tsv line: $it")
        cells[0] to cells[1]
    }

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "no function found in capi/include/ricemath_sht.h")
    val calls = wrapped()
    val reasons = missingNames()
    val faults = names.filter { name ->
        val f32 = name.endsWith("_f32")
        val base = camel(if (f32) name.removeSuffix("_f32") else name)
        val found = calls.any { (n, isFloat) ->
            if (f32) (n == base && isFloat) || n == base + "F32" else n == base && !isFloat
        }
        !found && name !in reasons
    }
    check(faults.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $faults")
    println("coverage ok: ${names.size - reasons.size} wrapped, ${reasons.size} with a reason")
}

private fun numbers(text: String): DoubleArray = text.split(",").map { it.toDouble() }.toDoubleArray()

private fun family(name: String): Grid.Family = Grid.Family.valueOf(name.uppercase())

/** Evaluate one fixture row with the Double functions. */
private fun evaluate(name: String, a: List<String>): DoubleArray = when (name) {
    "gauss_legendre_rings" -> gaussLegendreRings(a[0].toInt()).let { it.cosines() + it.weights() }
    "legendre_column" ->
        legendreColumn(a[0].toInt(), a[2].toDouble(), a[1].toInt() - a[0].toInt() + 1)
    "legendre_value" -> doubleArrayOf(legendreValue(a[0].toInt(), a[1].toInt(), a[2].toDouble()))
    "ring_weights" -> ringWeights(Grid(family(a[0]), a[1].toInt(), 0)).weights()
    "synthesis_at" -> doubleArrayOf(
        synthesisAt(numbers(a[3]), a[0].toInt(), a[1].toDouble(), a[2].toDouble()),
    )
    "wigner_d" -> wignerD(a[0].toInt(), a[1].toDouble())
    "rotate" ->
        rotate(numbers(a[4]), a[0].toInt(), a[1].toDouble(), a[2].toDouble(), a[3].toDouble())
    "power_spectrum" -> powerSpectrum(numbers(a[1]), a[0].toInt())
    "spin_value" ->
        doubleArrayOf(spinValue(a[0].toInt(), a[1].toInt(), a[2].toInt(), a[3].toDouble()))
    "equal_area_rings" -> equalAreaRings(a[0].toInt())
    "polar" -> polar(
        a[0].toDouble(),
        a[1].toDouble(),
        doubleArrayOf(a[2].toDouble(), a[3].toDouble(), a[4].toDouble()),
    ).let { doubleArrayOf(it.amplitude(), it.amplitudeStdDev(), it.phase(), it.phaseStdDev()) }
    else -> throw AssertionError("unknown fixture function $name")
}

/** Evaluate one fixture row with the Float functions. Null when the data has no Float form. */
private fun evaluate32(name: String, a: List<String>): DoubleArray? {
    fun f(i: Int) = a[i].toFloat()
    fun fs(i: Int) = numbers(a[i]).map { it.toFloat() }.toFloatArray()
    fun d(x: FloatArray) = x.map { it.toDouble() }.toDoubleArray()
    return when (name) {
        "legendre_column" -> d(legendreColumn(a[0].toInt(), f(2), a[1].toInt() - a[0].toInt() + 1))
        "legendre_value" -> doubleArrayOf(legendreValue(a[0].toInt(), a[1].toInt(), f(2)).toDouble())
        "wigner_d" -> d(wignerD(a[0].toInt(), f(1)))
        "power_spectrum" -> d(powerSpectrum(fs(1), a[0].toInt()))
        else -> null
    }
}

private fun rows(): List<List<String>> =
    File("tests/fixtures/values.tsv").readLines()
        .filter { !it.startsWith("#") && !it.startsWith("function\t") }
        .map { it.split("\t") }
        .onEach { check(it.size == 5 && it[2].isEmpty(), "fixture row $it") }

private fun replay() {
    val data = rows()
    check(data.size > 100, "fixture rows replayed")
    var floatRows = 0
    for (row in data) {
        val args = row[1].split(";")
        val want = numbers(row[3])
        val scale = if (row[4].isEmpty()) 1.0 else row[4].toDouble()
        val got = evaluate(row[0], args)
        check(got.size == want.size, "${row[0]} length")
        val tolerance = if (row[0].startsWith("legendre_")) 32768 * 1.0.ulp else 1e-12
        for (i in got.indices) {
            check(
                abs(got[i] - want[i]) <= tolerance * max(1.0, scale),
                "${row[0]} ${row[1]} item $i: ${got[i]} vs ${want[i]}",
            )
        }
        val got32 = evaluate32(row[0], args) ?: continue
        floatRows++
        check(got32.size == want.size, "${row[0]} float length")
        for (i in got32.indices) {
            val bound = 2e-4 * max(1.0, max(scale, abs(want[i])))
            check(
                abs(got32[i] - want[i]) <= bound,
                "float ${row[0]} ${row[1]} item $i: ${got32[i]} vs ${want[i]}",
            )
        }
    }
    val covered = data.map { it[0] }.toSet()
    for (name in headerNames().filter { !it.endsWith("_f32") && it !in covered }) {
        println("no replay data: $name (the file tests/fixtures/values.tsv has no row for it)")
    }
    // Zero deviations give zero uncertainty, and the values equal the plain call.
    val coef = doubleArrayOf(1.0, 0.0, 0.5, 0.0, 0.25, 0.125)
    val grid = Grid(Grid.Family.GAUSS_LEGENDRE, 2, 5)
    val plain = synthesis(coef, 1, grid)
    val u = synthesisU(coef, doubleArrayOf(0.0), 1, grid)
    for (i in plain.indices) {
        check(plain[i] == u.value()[i] && u.uncertainty()[i] == 0.0, "synthesisU zero deviation")
    }
    val back = analysis(plain, grid, 1)
    for (i in coef.indices) check(abs(back[i] - coef[i]) < 1e-12, "analysis round trip $i")
    println("replay ok: ${data.size} rows in Double, $floatRows rows also in Float")
}

private fun errors() {
    try {
        synthesis(DoubleArray(2), 1, Grid(Grid.Family.GAUSS_LEGENDRE, 2, 5))
        throw AssertionError("no error for a wrong buffer length")
    } catch (e: ShtException) {
        check(e.kind() == ErrorKind.LENGTH && e.argument() == "coefficients", "error fields: $e")
        check(e.reason() == "length 1, expected 3", "error reason: ${e.reason()}")
    }
    try {
        synthesis(FloatArray(2), 1, Grid(Grid.Family.GAUSS_LEGENDRE, 2, 5))
        throw AssertionError("no Float length error")
    } catch (e: ShtException) {
        check(e.kind() == ErrorKind.LENGTH && e.argument() == "coefficients", "Float error fields: $e")
        check(e.reason() == "length 1, expected 3", "Float error reason: ${e.reason()}")
    }
    try {
        gaussLegendreRings(count = -1)
        throw AssertionError("no error for a negative count")
    } catch (e: ShtException) {
        check(e.kind() == ErrorKind.INVALID && e.argument() == "count", "error fields: $e")
    }
    println("errors ok")
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page says: in preparation")
    check(text.contains("\n## Release notes"), "no Release notes")
    check(text.contains("not for Android"), "no Android line")
    val reasons = missingNames()
    val functions = Regex("(?m)^\\| `(\\w+)\\(").findAll(text).map { it.groupValues[1] }.toSet()
    val missing = wrapped().map { snake(it.first.removeSuffix("F32")) }.toSet()
        .filter { it !in functions } +
        reasons.keys.map { it.removeSuffix("_f32") }.filter { it !in functions }
    check(missing.isEmpty(), "functions with no line in the table of the page: $missing")
    println("page ok: ${functions.size} lines in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("name a test: coverage, replay, errors or page")
    }
}
