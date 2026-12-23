package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.ArtsInfo
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.PigmentRow
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.Swatch
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.Was
import io.github.scrimas.mhgusaveeditor.ui.choose

/** Hunting style and Hunter Arts, of what the hunter has on ([where] -1) or of the My Set shown (0). */
@Composable
fun ArtsForm(where: Int, arts: ArtsInfo, key: String) = Column {
    val api = Editor.api
    val styles = listOf(tr("Guild Style"), tr("Striker Style"), tr("Aerial Style"), tr("Adept Style"), tr("Alchemy Style"), tr("Valor Style"))
    val count = arts.slots + 1
    if (arts.weapon.isNotEmpty()) Note(tr("Arts for the {}", arts.weapon), Modifier.padding(16.dp, 0.dp, 16.dp, 8.dp))
    Entries(count) { i ->
        if (i == 0) {
            ChoiceEntry(tr("Style"), styles, arts.style, count = count, key = key) { api.setArts(where, "style", 0, it) }
            return@Entries
        }
        val a = i - 1
        val pick = arts.picks[a]
        val label = tr("Art {}", i)
        Entry(
            arts.choices.getOrElse(pick) { "—" }, index = i, count = count, overline = label, key = key,
            trailing = {
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (pick != 0) Chip(tr("SP Art"), arts.sp[a]) { api.setArts(where, "sp", a, if (arts.sp[a]) 0 else 1) }
                    Glyph(R.drawable.ic_chevron_down)
                }
            },
        ) { choose(label, arts.choices, pick) { api.setArts(where, "art", a, it) } }
    }
    Foot(arts.warning, arts.was, key)
}

/** The armor's pigments, [where] as in [ArtsForm]. */
@Composable
fun PigmentForm(where: Int, rows: List<PigmentRow>, was: String, key: String) = Column {
    val api = Editor.api
    Entries(rows.size) { i ->
        val r = rows[i]
        Entry(
            r.part, index = i, count = rows.size, sub = if (r.own) tr("the armor's own colour") else r.hex, key = key,
            leading = { Swatch(r.colour, Modifier.alpha(if (r.own) 0.38f else 1f)) },
            trailing = if (r.own) null else ({ TextButton({ api.ownPigment(where, i) }, ButtonDefaults.shapes()) { Text(tr("Armor's own colour")) } }),
        ) { pickColour(r.part, r.colour) { hex -> api.setPigment(where, i, hex) } }
    }
    Foot("", was, key)
}

/** What holds for a whole group of entries, under them: why the game cannot make it, the value in the file. */
@Composable
internal fun Foot(warning: String, was: String, key: String) = Column(Modifier.padding(horizontal = 16.dp)) {
    if (warning.isNotEmpty()) Warning(tr("The game cannot make this: {}.", warning), Modifier.padding(top = 8.dp))
    Was(was, key)
}
