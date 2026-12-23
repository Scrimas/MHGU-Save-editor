package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Badge
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Confidence
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.PetRow
import io.github.scrimas.mhgusaveeditor.bridge.UnlockRow
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.ConfidenceLabel
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.GlyphButton
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.ListDetail
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.NumberEntry
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.SwitchEntry
import io.github.scrimas.mhgusaveeditor.ui.TextEntry
import io.github.scrimas.mhgusaveeditor.ui.Was
import io.github.scrimas.mhgusaveeditor.ui.preview

/** What the game unlocks as you play, list by list; the village pets and the Moofahs have a form of their own. */
@Composable
fun UnlocksPage(pad: PaddingValues) {
    val api = Editor.api
    var open by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(api.jumpSeq) { if (api.highlight.isNotEmpty()) open = true }
    ListDetail(open, { open = false }, detail = { wide -> key(api.unlockSel) { Unlock(wide, pad) { open = false } } }) { wide ->
        val rows = api.unlockRows
        val places = remember(rows) { places(rows) }
        LazyColumn(contentPadding = pad) {
            items(rows.size, { rows[it].index }) { i ->
                val r = rows[i]
                Column(Modifier.padding(horizontal = Gutter).padding(bottom = ListItemDefaults.SegmentedGap)) {
                    if (r.group.isNotEmpty()) Heading(r.group)
                    Entry(
                        r.name, index = places[i].first, count = places[i].second, changed = r.changed, selected = wide && r.index == api.unlockSel,
                        trailing = {
                            Text(r.count, style = MaterialTheme.typography.labelLarge)
                            if (!wide) Glyph(R.drawable.ic_chevron_right)
                        },
                    ) {
                        api.selectUnlock(r.index)
                        open = true
                    }
                }
            }
        }
    }
}

/** Each list's index in its group, and the group's size. */
private fun places(rows: List<UnlockRow>): List<Pair<Int, Int>> {
    val starts = rows.indices.filter { it == 0 || rows[it].group.isNotEmpty() } + rows.size
    return starts.zipWithNext().flatMap { (from, to) -> List(to - from) { it to to - from } }
}

/** The list picked, under its name. */
@Composable
private fun Unlock(wide: Boolean, pad: PaddingValues, onBack: () -> Unit) {
    val api = Editor.api
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.padding(start = if (wide) 24.dp else 4.dp, end = Gutter, top = if (wide) 16.dp else 0.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
            if (!wide) GlyphButton(R.drawable.ic_back, tr("Back"), onClick = onBack)
            Text(api.unlockTitle, Modifier.weight(1f), style = MaterialTheme.typography.titleLargeEmphasized)
            if (api.unlockDerived) ConfidenceLabel(Confidence.Derived)
        }
        if (api.unlockPets) Pets(pad) else UnlockEntries(pad)
    }
}

@Composable
private fun UnlockEntries(pad: PaddingValues) {
    val api = Editor.api
    val missing = api.unlockMissing
    val head = @Composable {
        Note(api.unlockNote, Modifier.padding(horizontal = Gutter + 8.dp).padding(bottom = 12.dp))
        ListHead(Page.Unlocks, api.unlockSearch, tr("Search"), {
            api.unlockSearch = it
            api.filterUnlocks()
        }) {
            Chip(tr("Missing only"), missing) {
                api.unlockMissing = !missing
                api.filterUnlocks()
            }
            if (api.unlockEditable) {
                ActionChip(tr("Unlock all…"), R.drawable.ic_unlock) { preview("unlocks:all") }
                ActionChip(tr("Lock all…"), R.drawable.ic_close) { preview("unlocks:none") }
            }
        }
    }
    EntryGrid(api.unlockCells, { it.key }, pad, if (missing) tr("Nothing is missing here.") else tr("Nothing matches the search."), head = head) { index, count, c ->
        Entry(
            c.name, Modifier.semantics { selected = c.on }, index, count, sub = c.sub, changed = c.changed, enabled = c.enabled || !c.check,
            trailing = {
                if (c.new) Badge(containerColor = MaterialTheme.colorScheme.tertiary) { Text(tr("NEW")) }
                // (a shop's list is only shown: the game works out what it sells)
                if (c.check) Checkbox(c.on, null, enabled = c.enabled) else if (c.on) Glyph(R.drawable.ic_check, tint = MaterialTheme.colorScheme.primary)
            },
            onClick = if (c.check) ({ api.setUnlock(c.key, !c.on) }) else null,
        )
    }
}

/** The village pets, then the Moofahs. */
@Composable
private fun Pets(pad: PaddingValues) {
    val api = Editor.api
    val side = Modifier.padding(horizontal = 8.dp)
    Column(
        Modifier.verticalScroll(rememberScrollState()).widthIn(max = 640.dp).padding(horizontal = Gutter)
            .padding(top = pad.calculateTopPadding(), bottom = pad.calculateBottomPadding()),
    ) {
        Note(tr("A pet is adopted from its village's pet menu the first time it is used; that gives its first costume. A pet wears costumes of its own kind: Moofy's or the Poogies'."), side)
        api.pets.forEach { Pet(it) }
        Heading(tr("Moofah affection"))
        Note(tr("Petting a Moofah raises it by one, up to 10, and each quest lowers it by 2. At 6 the game unlocks the title word Moofah, which an edit to 6 or more also does."), side.padding(bottom = 12.dp))
        val names = listOf(tr("Bherna Moofah 1"), tr("Bherna Moofah 2"), tr("Palico Ranch Moofah 1"), tr("Palico Ranch Moofah 2"))
        Entries(api.moofahs.size) { i -> NumberEntry(names[i], api.moofahs[i], 10, index = i, count = api.moofahs.size) { api.setMoofah(i, it) } }
        Column(side) { Was(api.wasMoofahs, "moofahs") }
        Heading(tr("Moofah gifts"))
        Note(tr("A Bherna Moofah gives a Moofah Fleeceball the first time it is petted after a quest, counted up to 10. At 10 the game grants the award Ball of Moofah Wool after the next petting; an edit to 10 grants it now."), side.padding(bottom = 12.dp))
        NumberEntry(tr("Fleeceballs received"), api.moofahGifts, 10, was = api.wasMoofahGifts, key = "moofah-gifts") { api.setMoofahGifts(it) }
    }
}

@Composable
private fun Pet(p: PetRow) {
    val api = Editor.api
    Heading(p.place)
    Entries(3) { i ->
        when (i) {
            0 -> Block(index = 0, count = 3) { TextEntry(tr("Name of the pet of {}", p.place), p.name) { api.setPet(p.index, "name", it) } }
            1 -> ChoiceEntry(tr("Costume"), p.costumes, p.costume, index = 1, count = 3) { api.setPet(p.index, "costume", "$it") }
            else -> SwitchEntry(tr("Adopted"), p.adopted, index = 2, count = 3, was = p.was, key = "pet:${p.index}") { api.setPet(p.index, "adopted", if (it) "1" else "0") }
        }
    }
}
