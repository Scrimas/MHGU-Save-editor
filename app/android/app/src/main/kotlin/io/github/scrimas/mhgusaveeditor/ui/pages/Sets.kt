package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.GlyphButton
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.ListDetail
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.ReorderList
import io.github.scrimas.mhgusaveeditor.ui.TextEntry
import io.github.scrimas.mhgusaveeditor.ui.Was
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

/** My Sets, or the Palico sets: the list a long press reorders, and the set picked. */
@Composable
internal fun SetsTab(palico: Boolean, api: Api, pad: PaddingValues) {
    val list = if (palico) "palset" else "myset"
    var open by rememberSaveable { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val focus = LocalFocusManager.current
    // Review opened the page at one of a set's fields: they are all in the detail
    LaunchedEffect(Editor.api.highlight) { if (Editor.api.highlight.startsWith("$list:")) open = true }
    // (a name still being typed goes to the set it belongs to)
    val close = {
        focus.clearFocus()
        open = false
    }
    ListDetail(open, close, detail = { wide -> key(api.setDetail.index) { SetForm(list, api, pad, if (wide) null else close) } }) { wide ->
        ReorderList(
            list, api.setRows, api.setRowsH, PaddingValues(Gutter, pad.calculateTopPadding(), Gutter, pad.calculateBottomPadding()),
            if (wide) api.setDetail.index else -1,
        ) { k ->
            focus.clearFocus()
            api.selectSet(k)
            // once it is there, or the one before it would show first
            scope.launch {
                snapshotFlow { api.setDetail.index }.first { it == k }
                open = true
            }
        }
    }
}

@Composable
private fun SetForm(list: String, api: Api, pad: PaddingValues, onBack: (() -> Unit)?) {
    val d = api.setDetail
    val field = "$list:${d.index}"
    val focus = LocalFocusManager.current
    fun move(by: Int) {
        focus.clearFocus()
        api.reorderKey(list, d.index, by)
    }
    Detail(
        if (d.palico) tr("Palico set {}", d.index + 1) else tr("My Set {}", d.index + 1), pad, onBack,
        actions = {
            GlyphButton(R.drawable.ic_arrow_up, tr("Move up"), enabled = d.index > 0) { move(-1) }
            GlyphButton(R.drawable.ic_arrow_down, tr("Move down"), enabled = d.index < (api.setRows.lastOrNull()?.last ?: 0)) { move(1) }
        },
    ) {
        if (!d.palico && !d.used) {
            Block(key = "$field:name", padding = PaddingValues(20.dp)) {
                Note(tr("An unused set. Save what you have on into it, as the game's Register does, then change it here."))
                Button(api::setFromCurrent, ButtonDefaults.shapes()) { Text(tr("Save what you have on")) }
                Was(d.wasName, "$field:name")
            }
            return@Detail
        }
        val name = if (d.palico) field else "$field:name"
        Block(key = name) {
            TextEntry(tr("Set name"), d.name) { api.setSetName(it) }
            Was(d.wasName, name)
        }
        Heading(tr("Gear"))
        Note(
            if (d.palico) tr("Pieces of the Palico box.")
            else tr("Pieces of the hunter box, with the decorations they hold. A piece a set uses can't be replaced or removed from the box."),
            Modifier.padding(16.dp, 0.dp, 16.dp, 8.dp),
        )
        Entries(d.pieces.size) { i ->
            val p = d.pieces[i]
            ChoiceEntry(p.part, p.choices, p.pick, index = i, count = d.pieces.size, key = if (d.palico) field else "$field:gear") { api.setSetPiece(i, it) }
        }
        Foot(d.warnGear, d.wasGear, "$field:gear")
        if (!d.palico) {
            Heading(tr("Style and Hunter Arts"))
            ArtsForm(0, d.arts, "$field:arts")
            Heading(tr("Pigment"))
            Note(tr("The colours the hunter wears with this set, applied when it is loaded."), Modifier.padding(16.dp, 0.dp, 16.dp, 8.dp))
            PigmentForm(0, d.pigment, d.wasPigment, "$field:pigment")
        }
        val count = if (d.palico) 1 else 2
        Entries(count, Modifier.padding(top = 24.dp)) { i ->
            if (i < count - 1) Entry(tr("Replace with what you have on"), index = i, count = count, leading = { Glyph(R.drawable.ic_swap) }) { api.setFromCurrent() }
            else Entry(tr("Clear set"), index = i, count = count, leading = { Glyph(R.drawable.ic_delete) }) { api.clearSet() }
        }
    }
}
