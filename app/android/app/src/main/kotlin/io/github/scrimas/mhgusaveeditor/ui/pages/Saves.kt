package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.SlotInfo
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.bridge.trn
import io.github.scrimas.mhgusaveeditor.ui.Ask
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.Sheet
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.entries

/** [text], or the last one that was not empty: a sheet keeps its title while it slides out. */
@Composable
internal fun keptText(text: String): String {
    val last = remember { arrayOf(text) }
    if (text.isNotEmpty()) last[0] = text
    return last[0]
}

/** Every copy taken before a write and before a restore; Restore puts one back. */
@Composable
fun SnapshotsSheet() {
    val api = Editor.api
    Sheet(api.snapshotsOpen, { api.snapshotsOpen = false }, title = tr("Snapshots")) {
        val rows = api.snapshots
        LazyColumn(contentPadding = PaddingValues(bottom = 24.dp)) {
            item { Note(tr("A copy of the whole save folder, taken before each write and before each restore."), Modifier.padding(24.dp, 0.dp, 24.dp, 16.dp)) }
            if (rows.isEmpty()) item { Empty(tr("No snapshots of this save yet. Write takes one first unless you untick it."), icon = R.drawable.ic_snapshot) }
            entries(rows, { it.dir }) { i, s ->
                Entry(
                    s.`when`, index = i, count = rows.size, sub = s.before,
                    trailing = {
                        TextButton(
                            {
                                api.restoreWhen = s.`when`
                                api.restoreAsk = s.dir
                            },
                            ButtonDefaults.shapes(),
                        ) { Text(tr("Restore…")) }
                    },
                )
            }
        }
    }
    val dir = api.restoreAsk
    val staged = api.changeCount
    val text = listOfNotNull(
        tr("Every save file goes back to that copy. The save as it is now is snapshotted first, so you can undo this from Snapshots."),
        if (staged > 0) trn("Your staged change is dropped.", "Your {n} staged changes are dropped.", staged) else null,
    ).joinToString("\n\n")
    Ask(dir.isNotEmpty(), { api.restoreAsk = "" }, tr("Restore the save from {}?", api.restoreWhen), text, tr("Restore")) { api.restore(dir) }
}

/** Whole characters copied, swapped, deleted, exported or imported, and the picker of an MHXX save. */
@Composable
fun CharactersSheet() {
    val api = Editor.api
    Sheet(api.charactersOpen, { api.charactersOpen = false }, title = tr("Characters")) { Characters() }
    // (over the characters: an MHXX save was picked, which of its three slots)
    Sheet(api.mhxxTitle.isNotEmpty(), { api.mhxxTitle = "" }, title = keptText(api.mhxxTitle)) {
        val rows = api.mhxxRows
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = Gutter).padding(bottom = 24.dp)) {
            Entries(rows.size) { i ->
                val r = rows[i]
                Entry(r.name, index = i, count = rows.size, sub = r.sub, enabled = api.mhxxExport || r.used) { api.mhxxPick(i) }
            }
        }
    }
}

@Composable
private fun Characters() {
    val api = Editor.api
    val slots = api.slots
    val labels = slots.mapIndexed { i, s -> if (s.used) "${i + 1} · ${s.name}" else tr("{} · empty", i + 1) }
    var from by remember { mutableIntStateOf(api.slot) }
    var to by remember { mutableIntStateOf(if (api.slot == 0) 1 else 0) }
    var xx by remember { mutableIntStateOf(api.slot) }
    fun used(i: Int) = slots.getOrNull(i)?.used == true
    Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = Gutter).padding(bottom = 24.dp), Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) {
        Note(tr("Copy, swap, delete, export or import whole characters. Each change is staged: it shows in Review and goes into the save with Write."), Modifier.padding(8.dp, 0.dp, 8.dp, 16.dp))
        slots.forEachIndexed { i, s -> Character(s, labels[i], i, slots.size) }

        Heading(tr("Copy"))
        ChoiceEntry(tr("From"), labels, from, index = 0, count = 2) { from = it }
        ChoiceEntry(tr("to"), labels, to, index = 1, count = 2) { to = it }
        if (from != to && used(from) && used(to)) Warning(tr("Copy replaces {} in slot {}.", slots[to].name, to + 1), Modifier.padding(8.dp, 4.dp))
        Row(Modifier.align(Alignment.End), Arrangement.spacedBy(8.dp)) {
            OutlinedButton({ api.slotSwap(from, to) }, ButtonDefaults.shapes(), enabled = from != to && (used(from) || used(to))) { Text(tr("Swap")) }
            Button({ api.slotCopy(from, to) }, ButtonDefaults.shapes(), enabled = from != to && used(from)) { Text(tr("Copy")) }
        }

        // MHXX: the 3DS game, or the Japanese Switch release
        Heading(tr("MHXX"))
        ChoiceEntry(tr("Character"), labels, xx) { xx = it }
        OutlinedButton({ api.mhxxExportStart(xx) }, ButtonDefaults.shapes(), Modifier.align(Alignment.End), enabled = used(xx)) { Text(tr("Export to an MHXX save…")) }
        Note(
            tr("Import… also takes a character from an MHXX save: the system file of a JKSM or Checkpoint backup (3DS), or of JKSV or Checkpoint (Switch). Unequip gear the other game lacks before moving a character."),
            Modifier.padding(8.dp),
        )
        Note(tr("An MHXX character is Derived: not checked in game yet. Delete leaves the slot as one never used; a new character is made there in game."), Modifier.padding(horizontal = 8.dp))
    }
}

/** One of the three slots, with what can be done to it alone. */
@Composable
private fun Character(s: SlotInfo, label: String, index: Int, count: Int) {
    val api = Editor.api
    val colors = MaterialTheme.colorScheme
    Block(index = index, count = count) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(44.dp).clip(MaterialShapes.Cookie9Sided.toShape()).background(if (s.used) colors.tertiaryContainer else colors.surfaceContainerHighest), Alignment.Center) {
                Text(if (s.used) s.initial else "${index + 1}", style = MaterialTheme.typography.titleMediumEmphasized)
            }
            Column(Modifier.weight(1f)) {
                Text(label, style = MaterialTheme.typography.titleMediumEmphasized)
                Note(if (s.used) tr("HR {} · {}", s.hr, s.playtime) else tr("No character in this slot"))
            }
        }
        FlowRow(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp, Alignment.End)) {
            if (s.used) TextButton({ api.slotDelete(index) }, ButtonDefaults.shapes(), colors = ButtonDefaults.textButtonColors(contentColor = colors.error)) { Text(tr("Delete")) }
            if (s.used) FilledTonalButton({ api.slotExport(index) }, ButtonDefaults.shapes()) { Text(tr("Export…")) }
            FilledTonalButton({ api.slotImport(index) }, ButtonDefaults.shapes()) { Text(tr("Import…")) }
        }
    }
}
