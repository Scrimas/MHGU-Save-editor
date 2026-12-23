package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.EquipDetail
import io.github.scrimas.mhgusaveeditor.bridge.EquipRow
import io.github.scrimas.mhgusaveeditor.bridge.PickItem
import io.github.scrimas.mhgusaveeditor.bridge.Picture
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.bridge.trn
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.Chips
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.GameIcon
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.GlyphButton
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.ListDetail
import io.github.scrimas.mhgusaveeditor.ui.ListSearch
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.NumberEntry
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.PageNote
import io.github.scrimas.mhgusaveeditor.ui.SearchField
import io.github.scrimas.mhgusaveeditor.ui.Segments
import io.github.scrimas.mhgusaveeditor.ui.Sheet
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.Was
import io.github.scrimas.mhgusaveeditor.ui.entries
import io.github.scrimas.mhgusaveeditor.ui.over
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

/** The hunter's and the Palicoes' equipment boxes, then the sets made of their pieces (Sets.kt). */
@Composable
fun EquipmentPage(tab: Int, api: Api, pad: PaddingValues) = if (tab < 2) BoxTab(tab == 0, api, pad) else SetsTab(tab == 3, api, pad)

@Composable
private fun BoxTab(hunter: Boolean, api: Api, pad: PaddingValues) {
    var open by rememberSaveable { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val focus = LocalFocusManager.current
    // (a number still being typed goes to the piece it belongs to)
    val close = {
        focus.clearFocus()
        open = false
    }
    ListDetail(open, close, detail = { wide ->
        if (api.equipDetail.slot < 0) Empty(tr("Pick a piece, or add one to the first free slot."), icon = R.drawable.ic_equipment)
        else key(api.equipDetail.slot) { Piece(hunter, api, pad, if (wide) null else close) }
    }) { wide ->
        Pieces(hunter, api, pad, if (wide) api.equipDetail.slot else -1) { e ->
            focus.clearFocus()
            api.selectEquip(e.slot)
            if (e.kindCode == 0) pickPiece(e.slot)
            // once it is there, or the one before it would show first
            else scope.launch {
                snapshotFlow { api.equipDetail.slot }.first { it == e.slot }
                open = true
            }
        }
    }
}

private fun fieldOf(hunter: Boolean, slot: Int) = (if (hunter) "equip:hunter:" else "equip:palico:") + slot

/** A box: its search and filters, which stay in place, over up to 4,000 slots. */
@Composable
private fun Pieces(hunter: Boolean, api: Api, pad: PaddingValues, selected: Int, onPick: (EquipRow) -> Unit) {
    val rows = api.equipRows
    val state = rememberLazyListState()
    // rows that change leave a list at its top there: by its keys it would follow its first row down
    DisposableEffect(rows) {
        if (state.firstVisibleItemIndex == 0 && state.firstVisibleItemScrollOffset == 0) state.requestScrollToItem(0)
        onDispose {}
    }
    LaunchedEffect(Editor.api.jumpSeq) {
        // (after the page's note)
        val row = Editor.api.jumpRow
        val view = state.layoutInfo
        // (a row picked in the list is a jump too: it stays where it is)
        val seen = view.visibleItemsInfo.any { it.index == row + 1 && it.offset + it.size > 0 && it.offset < view.viewportEndOffset - view.afterContentPadding }
        if (row in rows.indices && !seen) state.scrollToItem(row + 1, -view.viewportSize.height / 3)
    }
    Column {
        ListSearch {
            Column(Modifier.padding(top = pad.calculateTopPadding())) {
                Row(Modifier.padding(horizontal = Gutter), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
                    SearchField(Editor.api.equipSearch, if (hunter) tr("Search name, weapon type or skill") else tr("Search name or type"), Modifier.weight(1f)) {
                        api.equipSearch = it
                        api.searchEquipList(it)
                        state.requestScrollToItem(0)
                    }
                    FilledIconButton({ pickPiece(-1) }, IconButtonDefaults.shapes(), Modifier.size(56.dp), enabled = api.equipFree >= 0) { Glyph(R.drawable.ic_add, tr("Add equipment")) }
                }
                Chips(Modifier.padding(vertical = 4.dp)) {
                    // the Palico box has no talismans: the filter is All there (Page.select)
                    val now = Editor.api.equipFilter.let { if (it == "talisman" && !hunter) "all" else it }
                    listOfNotNull(
                        "all" to tr("All"), "weapon" to tr("Weapons"), "armor" to tr("Armor"), if (hunter) "talisman" to tr("Talismans") else null, "empty" to tr("Empty"),
                    ).forEach { (id, name) ->
                        Chip(name, now == id) {
                            api.equipFilter = id
                            api.filterEquip(id)
                            state.requestScrollToItem(0)
                        }
                    }
                }
            }
        }
        LazyColumn(Modifier.fillMaxSize(), state, PaddingValues(bottom = pad.calculateBottomPadding())) {
            item { Box(Modifier.padding(bottom = 8.dp)) { PageNote(Page.Equipment) } }
            if (rows.isEmpty()) item { Empty(tr("Nothing in the box matches.")) }
            entries(rows, { it.slot }) { i, e ->
                Entry(
                    e.title, index = i, count = rows.size, overline = e.status, sub = e.sub, warning = e.warning, key = fieldOf(hunter, e.slot),
                    changed = e.changed, selected = e.slot == selected, leading = { PieceIcon(e.icon, e.kindCode == 0) }, trailing = { Text("${e.slot + 1}") },
                ) { onPick(e) }
            }
        }
    }
}

@Composable
private fun PieceIcon(icon: Picture, empty: Boolean) {
    if (!empty) return GameIcon(icon)
    Box(Modifier.size(48.dp).border(1.dp, MaterialTheme.colorScheme.outlineVariant, MaterialTheme.shapes.medium), Alignment.Center) {
        Glyph(R.drawable.ic_add, tint = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

/** A detail's column, no wider than a form reads well. [onBack]: where it covers its list. */
@Composable
internal fun Detail(title: String, pad: PaddingValues, onBack: (() -> Unit)?, actions: @Composable RowScope.() -> Unit = {}, content: @Composable ColumnScope.() -> Unit) =
    Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState()), Alignment.TopCenter) {
        Column(Modifier.widthIn(max = 640.dp).fillMaxWidth().padding(pad).padding(horizontal = Gutter)) {
            Row(Modifier.heightIn(min = 48.dp).padding(bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                if (onBack != null) GlyphButton(R.drawable.ic_back, tr("Back"), onClick = onBack)
                Text(title, Modifier.weight(1f).padding(horizontal = 8.dp), style = MaterialTheme.typography.titleLargeEmphasized)
                actions()
            }
            content()
        }
    }

/** The piece picked: what it is, then what can change on it. */
@Composable
private fun Piece(hunter: Boolean, api: Api, pad: PaddingValues, onBack: (() -> Unit)?) {
    val d = api.equipDetail
    val field = fieldOf(hunter, d.slot)
    val rows = api.equipRows
    // (the detail has no icon of its own; a filter may leave its row out)
    val icon = remember(rows, d.slot) { rows.firstOrNull { it.slot == d.slot }?.icon ?: Picture.None }
    Detail(if (hunter) tr("Hunter box") else tr("Palico box"), pad, onBack) {
        Block(key = field, padding = PaddingValues(20.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
                if (d.kindCode != 0) GameIcon(icon, size = 72.dp, shape = MaterialTheme.shapes.large)
                Column(Modifier.weight(1f)) {
                    Text(d.name, style = MaterialTheme.typography.headlineSmallEmphasized)
                    Note(if (d.id > 0) tr("{} · box slot {} · ID {}", d.kind, d.slot + 1, d.id) else tr("{} · box slot {}", d.kind, d.slot + 1))
                }
            }
            if (d.warning.isNotEmpty()) Warning(tr("The game cannot make this: {}.", d.warning))
            Was(d.was, field)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                val free = d.uses.isEmpty()
                if (d.kindCode == 0) {
                    Button({ pickPiece(d.slot) }, ButtonDefaults.shapes(), enabled = free) { Text(tr("Add equipment here")) }
                } else {
                    FilledTonalButton({ pickPiece(d.slot, d.id, d.category) }, ButtonDefaults.shapes(), enabled = free) { Text(tr("Replace…")) }
                    OutlinedButton({ api.putEquip(d.slot, 0) }, ButtonDefaults.shapes(), enabled = free) { Text(tr("Remove")) }
                }
            }
            if (d.uses.isNotEmpty()) Note(tr("Used by {}. Change that in game before replacing or removing this piece.", d.uses))
        }
        if (d.kindCode == 0) return@Detail
        // Palico gear has neither levels nor decoration slots
        if (hunter && !d.isTalisman) {
            // (limit = min: no button to the highest level, which depends on the piece)
            NumberEntry(tr("Level"), d.level, 32, Modifier.padding(top = 12.dp), min = 1, limit = 1, was = d.wasLevel, key = field) { api.setEquip("level", it) }
        }
        if (d.isTalisman) Talisman(d, api)
        if (hunter && (d.decos.isNotEmpty() || d.decoSlots != 0)) Decorations(d, api)
        if (d.kindCode in 1..5) Look(d, api)
        Raw(d)
    }
}

@Composable
private fun Decorations(d: EquipDetail, api: Api) {
    val known = d.decoSlots >= 0
    Heading(tr("Decorations")) {
        if (known) Text(
            trn("{} of {n} slot used", "{} of {n} slots used", d.decoSlots, d.decoUsed), Modifier.padding(end = 8.dp),
            if (d.decoUsed > d.decoSlots) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.labelLarge,
        )
    }
    // past the free slots too, with a warning; an entry holds three at most
    val more = known && d.decos.size < 3
    val count = d.decos.size + if (more) 1 else 0
    Entries(count) { i ->
        val deco = d.decos.getOrNull(i)
        if (deco == null) Entry(tr("Add decoration"), index = i, count = count, leading = { Glyph(R.drawable.ic_add) }) { pickDeco(d) }
        else Entry(
            deco.name, index = i, count = count, sub = trn("{n} slot", "{n} slots", deco.size),
            trailing = { GlyphButton(R.drawable.ic_close, tr("Remove {}", deco.name)) { api.setEquip("deco-remove", deco.index) } },
        )
    }
    val under = Modifier.padding(16.dp, 8.dp, 16.dp, 0.dp)
    if (known && d.decoUsed > d.decoSlots) Warning(tr("Decorations that do not fit come after: the game never allows them."), under)
    if (!known) Note(tr("This build's game data has no slot counts: decorations can only be removed."), under)
}

@Composable
private fun Look(d: EquipDetail, api: Api) {
    Heading(tr("Transmog"))
    val count = if (d.transmogId != 0) 2 else 1
    Entries(count) { i ->
        if (i == 1) Entry(tr("Restore own look"), index = 1, count = 2, leading = { Glyph(R.drawable.ic_undo) }) { api.setEquip("transmog", 0) }
        else Entry(
            d.transmog.ifEmpty { tr("Own look") }, count = count, sub = if (d.canTransmog) tr("The piece keeps its skills, slots and defense; only its look changes.") else "",
            trailing = if (d.canTransmog) ({ Glyph(R.drawable.ic_swap, tr("Change look…")) }) else null,
            onClick = if (d.canTransmog) ({ pickLook(d) }) else null,
        )
    }
}

@Composable
private fun Talisman(d: EquipDetail, api: Api) {
    Heading(tr("Skills"))
    Note(d.tier, Modifier.padding(16.dp, 0.dp, 16.dp, 8.dp))
    Entries(4) { i ->
        val k = i / 2
        if (i % 2 == 0) ChoiceEntry(tr("Skill {}", k + 1), Editor.api.skillNames, if (k == 0) d.skill1 else d.skill2, index = i, count = 4) { api.setEquip("skill$k", it) }
        else NumberEntry(tr("Points of skill {}", k + 1), if (k == 0) d.points1 else d.points2, 20, index = i, count = 4, min = -10, limit = -10) { api.setEquip("points$k", it) }
    }
    Heading(tr("Decoration slots"))
    Segments(listOf("0", "1", "2", "3"), d.slots) { api.setEquip("slots", it) }
}

/** The entry's bytes, folded away. */
@Composable
private fun Raw(d: EquipDetail) {
    val on = Editor.api.equipAdvanced
    val count = if (on) 2 else 1
    Entries(count, Modifier.padding(top = 24.dp)) { i ->
        if (i == 0) Entry(tr("Advanced"), count = count, trailing = { Glyph(if (on) R.drawable.ic_chevron_down else R.drawable.ic_chevron_right) }) { Editor.api.equipAdvanced = !on }
        else Block(index = 1, count = 2) {
            Note(tr("The 36 bytes of this box entry. Select to copy."))
            SelectionContainer { Text(d.raw, fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.bodyMedium) }
        }
    }
}

/** What goes into box slot [slot] (-1: the first free one), in place of piece [id] of [category] when there is one. */
private fun pickPiece(slot: Int, id: Int = 0, category: Int = -1) {
    val api = Editor.api
    // (the Palico box has fewer categories than the hunter's, where the last one may have been picked)
    val start = if (category >= 0) category else api.equipCategory.takeIf { it in api.equipCategories.indices } ?: 0
    api.equipCategory = start
    api.pickMode = ""
    val n = (if (slot >= 0) slot else api.equipFree) + 1
    pick(
        if (id != 0) tr("Replace box slot {}", n) else tr("Add to box slot {}", n), tr("New pieces start at level 1 with no decorations; edit them afterwards."), tr("Search"),
        { api.pickEquip }, api::searchEquip, category = start, selected = { id != 0 && it.id == id && api.equipCategory == category },
    ) { api.putEquip(slot, it) }
}

/** The looks the piece shown can take. */
private fun pickLook(d: EquipDetail) {
    val api = Editor.api
    api.pickMode = "transmog"
    pick(
        tr("Look for {}", d.name), tr("The piece keeps its skills, slots and defense; only its look changes."), tr("Search"),
        { api.pickEquip }, api::searchEquip, selected = { it.id == d.transmogId },
    ) { api.setEquip("transmog", it) }
}

/** Decorations for the piece shown: those that fit its free slots first. */
private fun pickDeco(d: EquipDetail) {
    val api = Editor.api
    val free = (d.decoSlots - d.decoUsed).coerceAtLeast(0)
    pick(
        tr("Decoration for {}", d.name),
        trn(
            "{n} slot free. Decorations that do not fit come after: the game never allows them.",
            "{n} slots free. Decorations that do not fit come after: the game never allows them.", free,
        ),
        tr("Search decorations"), { api.pickDecos }, api::searchDecos, misfit = { it.max > free },
    ) { api.setEquip("deco-add", it) }
}

/** A sheet to search what the editor offers: [items] follows what is given to [search]. [category]: the one it opens at, when there are some. */
private fun pick(
    title: String, sub: String, hint: String, items: () -> List<PickItem>, search: (String) -> Unit, category: Int? = null,
    selected: (PickItem) -> Boolean = { false }, misfit: (PickItem) -> Boolean = { false }, onPick: (Int) -> Unit,
) {
    search("")
    over {
        Sheet(title, sub) {
            val api = Editor.api
            var text by remember { mutableStateOf("") }
            val list = rememberLazyListState()
            fun find(s: String) {
                text = s
                search(s)
                list.requestScrollToItem(0)
            }
            SearchField(text, hint, Modifier.padding(horizontal = Gutter), ::find)
            if (category != null) {
                LazyRow(
                    Modifier.fillMaxWidth(), rememberLazyListState((category - 1).coerceAtLeast(0)), PaddingValues(Gutter, 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(api.equipCategories.size) { i ->
                        Chip(api.equipCategories[i], i == api.equipCategory) {
                            api.equipCategory = i
                            find(text)
                        }
                    }
                }
            }
            val shown = items()
            // (as tall as the window: the sheet does not move with what the search finds)
            LazyColumn(Modifier.fillMaxSize().padding(top = 8.dp), list, PaddingValues(bottom = 24.dp)) {
                if (shown.isEmpty()) item { Empty(tr("Nothing found")) }
                entries(shown) { i, p ->
                    val bad = misfit(p)
                    Entry(p.name, index = i, count = shown.size, sub = if (bad) "" else p.sub, warning = if (bad) p.sub else "", selected = selected(p), leading = { GameIcon(p.icon) }) {
                        close()
                        onPick(p.id)
                    }
                }
            }
        }
    }
}
