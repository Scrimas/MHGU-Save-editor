package io.github.scrimas.mhgusaveeditor.bridge

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlin.math.abs

/** The language's catalog (app/gui/lang), as the editor sends it when the language is set. */
internal class Catalog(
    val language: String = "en",
    val thousands: String = ",",
    val one: Map<String, String> = emptyMap(),
    val many: Map<String, List<String>> = emptyMap(),
) {
    constructor(r: In) : this(r.string(), r.string(), r.map { string() }, r.map { list { string() } })

    private companion object {
        fun <T> In.map(value: In.() -> T): Map<String, T> = list { string() to value() }.toMap()
    }
}

// (state: what is on screen is composed again in the new language)
internal var catalog by mutableStateOf(Catalog())

/**
 * [text] in the editor's language, each `{}` (or `{0}`, `{1}`) replaced by an argument. The
 * text must be a literal: tools/i18n.py collects them.
 */
fun tr(text: String, vararg args: Any): String = fill(catalog.one[text] ?: text, args)

/** [one] or [many] by the number [n], which `{n}` in them stands for. */
fun trn(one: String, many: String, n: Int, vararg args: Any): String {
    val c = catalog
    val forms = c.many[one]
    // (Chinese has one form; French counts 0 with 1)
    val single = if (c.language == "fr") n in 0..1 else n == 1
    val text = forms?.let { it.getOrNull(if (single) 0 else 1) ?: it[0] } ?: if (single) one else many
    return fill(text.replace("{n}", num(n)), args)
}

/** A number with the language's thousands separator. */
fun num(n: Int): String {
    val digits = abs(n.toLong()).toString().reversed().chunked(3).joinToString(catalog.thousands).reversed()
    return if (n < 0) "-$digits" else digits
}

private val hole = Regex("""\{(\d*)\}""")

private fun fill(text: String, args: Array<out Any>): String {
    if (args.isEmpty()) return text
    var next = 0
    return hole.replace(text) { m -> args[m.groupValues[1].toIntOrNull() ?: next++].toString() }
}
