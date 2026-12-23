package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.activity.compose.BackHandler
import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.ItemSlot
import io.github.scrimas.mhgusaveeditor.bridge.PickItem
import io.github.scrimas.mhgusaveeditor.bridge.num
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ChangedDot
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.GameIcon
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.GlyphButton
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.ListDetail
import io.github.scrimas.mhgusaveeditor.ui.ListSearch
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.NumberField
import io.github.scrimas.mhgusaveeditor.ui.ReorderList
import io.github.scrimas.mhgusaveeditor.ui.SearchField
import io.github.scrimas.mhgusaveeditor.ui.ShapeIcon
import io.github.scrimas.mhgusaveeditor.ui.Sheet
import io.github.scrimas.mhgusaveeditor.ui.TextEntry
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.Was
import io.github.scrimas.mhgusaveeditor.ui.bleed
import io.github.scrimas.mhgusaveeditor.ui.entries
import io.github.scrimas.mhgusaveeditor.ui.flash
import io.github.scrimas.mhgusaveeditor.ui.over
import io.github.scrimas.mhgusaveeditor.ui.preview
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** The tabs of the page, as `Api.itemStore` numbers them. */
private const val BOX = 0
private const val POUCH = 1
private const val LOADOUTS = 2

/** The item box, the pouch and the loadouts, each as the game's grid of slots. */
@Composable
fun ItemsPage(tab: Int, api: Api, pad: PaddingValues) = if (tab == LOADOUTS) Loadouts(pad) else Store(tab, api, pad)

/** The item box or the pouch: the search and Add item stay, the bulk actions scroll with the slots. */
@Composable
private fun Store(tab: Int, api: Api, pad: PaddingValues) {
    val live = Editor.api
    val slots = api.itemSlots
    val grid = rememberLazyGridState()
    val scope = rememberCoroutineScope()
    val height = tileHeight()
    val above = with(LocalDensity.current) { (height + 8.dp).roundToPx() }
    LaunchedEffect(live.jumpSeq) {
        // (the head is the grid's first item; a row of slots stays in view over the one asked for)
        if (api === live && live.jumpRow >= 0) grid.scrollToItem(live.jumpRow + 1, -above)
        else if (live.highlight == "wystones") grid.scrollToItem(0)
    }
    Column {
        ListSearch {
            Row(Modifier.padding(Gutter, pad.calculateTopPadding(), Gutter, 0.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
                SearchField(live.itemFilter, if (tab == BOX) tr("Search the item box") else tr("Search the pouch"), Modifier.weight(1f)) {
                    live.itemFilter = it
                    live.filterItems(it)
                    scope.launch { grid.scrollToItem(0) }
                }
                FilledIconButton({ editSlot(ItemSlot(slot = api.itemFree), tab) }, IconButtonDefaults.shapes(), Modifier.size(56.dp), enabled = api.itemFree >= 0) {
                    Glyph(R.drawable.ic_add, tr("Add item"))
                }
            }
        }
        Box(Modifier.weight(1f)) {
            LazyVerticalGrid(
                SlotCells,
                state = grid,
                contentPadding = PaddingValues(Gutter, 12.dp, Gutter, pad.calculateBottomPadding()),
                verticalArrangement = Arrangement.spacedBy(8.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                item("head", { GridItemSpan(maxLineSpan) }, "head") {
                    Column(Modifier.padding(bottom = 4.dp), Arrangement.spacedBy(8.dp)) {
                        Row(Modifier.bleed().horizontalScroll(rememberScrollState()).padding(horizontal = Gutter), Arrangement.spacedBy(8.dp)) {
                            Bulk(R.drawable.ic_sort, tr("Sort & merge…")) { preview("items:sort") }
                            Bulk(R.drawable.ic_max, tr("Max counts…")) { preview("items:max") }
                            if (tab == BOX) Bulk(R.drawable.ic_fill, tr("Fill box…")) { live.fillShow() }
                        }
                        Note(tr("Confirmed in game except where marked"), Modifier.padding(horizontal = 4.dp))
                        if (tab == POUCH && live.wystonesOn) Entry(
                            tr("Wystones"), key = "wystones", changed = live.wasWystones.isNotEmpty(),
                            sub = live.wystoneSel.filter { it > 0 }.ifEmpty { listOf(0) }.mapNotNull { live.wystones.getOrNull(it) }.joinToString(", "),
                            leading = { ShapeIcon(R.drawable.ic_star) }, trailing = { Glyph(R.drawable.ic_chevron_right) }, onClick = ::openWystones,
                        )
                    }
                }
                if (slots.isEmpty()) item("none", { GridItemSpan(maxLineSpan) }) { Empty(tr("No slot matches the search.")) }
                tiles(slots, height, if (tab == BOX) "item:box:" else "item:pouch:") { editSlot(it, tab) }
            }
            if (slots.size > 200) Scroller(grid, Modifier.align(Alignment.TopEnd).padding(top = 12.dp, bottom = pad.calculateBottomPadding())) {
                slots.getOrNull((it - 1).coerceAtLeast(0))?.let { s -> num(s.slot + 1) } ?: ""
            }
        }
    }
}

@Composable
private fun Bulk(@DrawableRes icon: Int, text: String, onClick: () -> Unit) = FilledTonalButton(onClick, ButtonDefaults.shapes()) {
    Glyph(icon, modifier = Modifier.size(18.dp))
    Text(text, Modifier.padding(start = 8.dp))
}

/** Four slots a row on a phone, more as the window widens. */
private object SlotCells : GridCells {
    override fun Density.calculateCrossAxisCellSizes(availableSize: Int, spacing: Int): List<Int> {
        val n = ((availableSize + spacing) / (96.dp.roundToPx() + spacing)).coerceAtLeast(4)
        return with(GridCells.Fixed(n)) { calculateCrossAxisCellSizes(availableSize, spacing) }
    }
}

/** One height for every tile, with room for two lines of name at the phone's text size. */
@Composable
private fun tileHeight(): Dp = 86.dp + with(LocalDensity.current) { 28.sp.toDp() }

/** The slots as tiles; [key] and the slot's number are the key Review opens one by. */
private fun LazyGridScope.tiles(slots: List<ItemSlot>, height: Dp, key: String, onClick: (ItemSlot) -> Unit) =
    items(slots.size, { slots[it].slot }, contentType = { slots[it].id == 0 }) { i -> Tile(slots[i], height, key + slots[i].slot) { onClick(slots[i]) } }

@Composable
private fun Tile(it: ItemSlot, height: Dp, key: String, onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val shape = MaterialTheme.shapes.large
    val empty = it.id == 0
    val background = flash(key, if (empty) colors.surfaceContainerLow else colors.surfaceBright)
    val label = if (empty) tr("Slot {}: empty", it.slot + 1) else tr("Slot {}: {} ×{}", it.slot + 1, it.name, it.count)
    val state = if (it.was.isNotEmpty()) tr("was {}", it.was) else it.warning
    Box(Modifier.fillMaxWidth().height(height).clip(shape).background(background).clickable(role = Role.Button, onClick = onClick)) {
        Column(
            Modifier.padding(4.dp, 6.dp).clearAndSetSemantics {
                contentDescription = label
                if (state.isNotEmpty()) stateDescription = state
            },
            Arrangement.spacedBy(2.dp), Alignment.CenterHorizontally,
        ) {
            Row(Modifier.fillMaxWidth().height(16.dp).padding(horizontal = 6.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                Text(num(it.slot + 1), color = colors.onSurfaceVariant, maxLines = 1, style = MaterialTheme.typography.labelSmall)
                if (it.changed) ChangedDot()
            }
            if (empty) {
                Box(Modifier.size(48.dp), Alignment.Center) { Glyph(R.drawable.ic_add, tint = colors.outline) }
            } else {
                Box {
                    GameIcon(it.icon, Modifier.padding(horizontal = 8.dp), shape = MaterialTheme.shapes.medium)
                    // (its rim in the tile's colour cuts it out of the icon)
                    Text(
                        "×${it.count}",
                        Modifier.align(Alignment.BottomEnd).background(background, CircleShape).padding(2.dp)
                            .background(if (it.warning.isNotEmpty()) colors.error else if (it.changed) colors.primary else colors.secondaryContainer, CircleShape)
                            .padding(horizontal = 6.dp),
                        if (it.warning.isNotEmpty()) colors.onError else if (it.changed) colors.onPrimary else colors.onSecondaryContainer,
                        fontWeight = FontWeight.Bold, maxLines = 1, style = MaterialTheme.typography.labelMedium,
                    )
                }
            }
            Text(
                if (empty) tr("Empty") else it.name, Modifier.fillMaxWidth(), if (empty) colors.onSurfaceVariant else colors.onSurface,
                lineHeight = 14.sp, textAlign = TextAlign.Center, maxLines = 2, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelSmall,
            )
        }
    }
}

/**
 * A handle at the edge of a long grid, there while it moves: thousands of slots are many
 * flings. [label] names the item at an index of the grid while the handle is held.
 */
@Composable
private fun Scroller(grid: LazyGridState, modifier: Modifier, label: (Int) -> String) {
    val colors = MaterialTheme.colorScheme
    val motion = MaterialTheme.motionScheme
    val handle = with(LocalDensity.current) { 56.dp.roundToPx() }
    var track by remember { mutableIntStateOf(0) }
    var held by remember { mutableStateOf(false) }
    var at by remember { mutableFloatStateOf(0f) }
    var shown by remember { mutableStateOf(false) }
    val moving = held || grid.isScrollInProgress
    LaunchedEffect(moving) {
        if (!moving) delay(1500)
        shown = moving
    }
    fun last() = grid.layoutInfo.run { totalItemsCount - visibleItemsInfo.size }.coerceAtLeast(1)
    fun place() = (if (held) at else grid.firstVisibleItemIndex.toFloat() / last()).coerceIn(0f, 1f)
    Box(modifier.fillMaxHeight().onSizeChanged { track = it.height - handle }) {
        AnimatedVisibility(shown, Modifier.offset { IntOffset(0, (place() * track).toInt()) }, fadeIn(motion.fastEffectsSpec()), fadeOut(motion.defaultEffectsSpec())) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (held) Surface(shape = CircleShape, color = colors.primaryContainer, shadowElevation = 4.dp) {
                    Text(label(grid.firstVisibleItemIndex), Modifier.padding(16.dp, 8.dp).clearAndSetSemantics {}, style = MaterialTheme.typography.titleMediumEmphasized)
                }
                Box(
                    Modifier.size(28.dp, 56.dp).draggable(
                        rememberDraggableState {
                            at = (at + it / track.coerceAtLeast(1)).coerceIn(0f, 1f)
                            grid.requestScrollToItem((at * last()).toInt())
                        },
                        Orientation.Vertical,
                        startDragImmediately = true,
                        onDragStarted = {
                            at = place()
                            held = true
                        },
                        onDragStopped = { held = false },
                    ),
                    Alignment.CenterEnd,
                ) { Box(Modifier.padding(end = 4.dp).size(if (held) 12.dp else 6.dp, 48.dp).background(colors.primary, CircleShape)) }
            }
        }
    }
}

/** Edits the slot [at] of the box, the pouch or the loadout shown ([store]); an empty one starts at the list of items. */
private fun editSlot(at: ItemSlot, store: Int) = over {
    var item by remember { mutableStateOf(PickItem(at.id, at.name, at.icon, at.hasIcon, max = at.max)) }
    var count by remember { mutableIntStateOf(at.count.coerceAtLeast(1)) }
    var picking by remember { mutableStateOf(at.id == 0) }
    fun commit(id: Int, n: Int) {
        if (store == LOADOUTS) Editor.api.setLoadoutItem(at.slot, id, n) else Editor.api.setItem(at.slot, id, n)
        close()
    }
    Sheet {
        val where = when (store) {
            BOX -> tr("Item box slot {}", at.slot + 1)
            POUCH -> tr("Pouch slot {}", at.slot + 1)
            else -> tr("Loadout {} · position {}", Editor.api.loadoutSel + 1, at.slot + 1)
        }
        if (picking) {
            // Back: to the count when the slot has an item, else it closes the sheet
            BackHandler(item.id != 0) { picking = false }
            Picker(where, item.id) {
                if (it.id != item.id) count = if (it.id == at.id) at.count else 1
                item = it
                picking = false
            }
        } else {
            Count(
                at, item, count, store, where, { count = it }, { picking = true }, ::close,
                // (read when pressed: leaving the field may just have set the number typed)
                { commit(item.id, count) }, { commit(0, 0) },
            )
        }
    }
}

@Composable
private fun Count(
    at: ItemSlot, item: PickItem, count: Int, store: Int, where: String,
    onCount: (Int) -> Unit, onChange: () -> Unit, onClose: () -> Unit, onDone: () -> Unit, onEmpty: () -> Unit,
) {
    val focus = LocalFocusManager.current
    // where the game stops: 99 in the box, the item's carry limit in the pouch and the loadouts
    val limit = if (store == BOX) 99 else item.max
    Column(Modifier.verticalScroll(rememberScrollState()).imePadding().padding(24.dp, 0.dp, 24.dp, 24.dp), Arrangement.spacedBy(16.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
            GameIcon(item.icon, size = 72.dp, shape = MaterialTheme.shapes.largeIncreased)
            Column(Modifier.weight(1f)) {
                Text(item.name, style = MaterialTheme.typography.headlineSmallEmphasized)
                Note(where)
            }
        }
        Block {
            Text(tr("Count"), style = MaterialTheme.typography.titleSmallEmphasized)
            NumberField(count, 99, min = 1, limit = limit, label = tr("Count"), onChange = onCount)
            if (count > limit) Warning(tr("over the carry limit of {}: the game never makes this stack", limit))
            else if (store != BOX) Note(tr("of {} (carry limit)", limit))
            if (at.was.isNotEmpty() && store != LOADOUTS) Row(verticalAlignment = Alignment.CenterVertically) {
                Text(tr("was {}", at.was), Modifier.weight(1f, false), MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.bodySmall)
                TextButton({
                    Editor.api.undoValue((if (store == BOX) "item:box:" else "item:pouch:") + at.slot)
                    onClose()
                }) { Text(tr("Undo")) }
            }
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Bulk(R.drawable.ic_swap, tr("Change item"), onChange)
            if (at.id != 0) OutlinedButton(onEmpty, ButtonDefaults.shapes()) {
                Glyph(R.drawable.ic_delete, modifier = Modifier.size(18.dp))
                Text(if (store == LOADOUTS) tr("Empty position") else tr("Empty slot"), Modifier.padding(start = 8.dp))
            }
        }
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp, Alignment.End)) {
            TextButton(onClose, ButtonDefaults.shapes()) { Text(tr("Cancel")) }
            Button({
                // a number still being typed counts
                focus.clearFocus()
                onDone()
            }, ButtonDefaults.shapes()) { Text(tr("Done")) }
        }
    }
}

/** The items to choose from, the one the slot has marked. */
@Composable
private fun ColumnScope.Picker(where: String, id: Int, onPick: (PickItem) -> Unit) {
    val list = rememberLazyListState()
    val scope = rememberCoroutineScope()
    val items = Editor.api.pickItems
    // (the search is the editor's: one left from before must not narrow this list)
    LaunchedEffect(Unit) { Editor.api.searchPicker("") }
    Text(where, Modifier.padding(24.dp, 0.dp, 24.dp, 12.dp), style = MaterialTheme.typography.headlineSmallEmphasized)
    SearchField("", tr("Search items"), Modifier.padding(horizontal = Gutter)) {
        Editor.api.searchPicker(it)
        scope.launch { list.scrollToItem(0) }
    }
    // the sheet keeps its height while the search narrows the list
    LazyColumn(Modifier.weight(1f).imePadding(), list, PaddingValues(top = 12.dp, bottom = 24.dp)) {
        if (items.isEmpty()) item { Empty(tr("Nothing found")) }
        entries(items, { it.id }) { i, p ->
            Entry(p.name, index = i, count = items.size, sub = p.sub, selected = p.id == id, leading = { GameIcon(p.icon, size = 40.dp) }) { onPick(p) }
        }
    }
}

/** The Definitive Edition's Wystones: the hunter's pair, then the Prowler's. */
private fun openWystones() = over {
    val api = Editor.api
    Sheet(tr("Wystones")) {
        Column(Modifier.verticalScroll(rememberScrollState()).padding(Gutter, 0.dp, Gutter, 24.dp), Arrangement.spacedBy(12.dp)) {
            Note(
                tr("Definitive Edition: the stones taken on quests, as Manage Wystones picks them: the hunter's in the item box, the Prowler's in the Palico Board. A type goes in one slot of a pair."),
                Modifier.padding(horizontal = 8.dp),
            )
            Entries(api.wystoneSel.size) { k ->
                ChoiceEntry(
                    if (k < 2) tr("Wystone slot {}", k + 1) else tr("Prowler's Wystone slot {}", k - 1),
                    api.wystones, api.wystoneSel[k], index = k, count = api.wystoneSel.size,
                ) { api.setWystone(k, it) }
            }
            Was(api.wasWystones, "wystones")
        }
    }
}

/** The loadouts, reordered by a long press, and the one picked. */
@Composable
private fun Loadouts(pad: PaddingValues) {
    // (the editor builds them whatever the tab, only into the live state)
    val api = Editor.api
    val focus = LocalFocusManager.current
    // the name being typed goes to the loadout it was typed for, before another is picked
    fun select(k: Int) {
        focus.clearFocus()
        api.selectLoadout(k)
    }
    ListDetail(api.loadoutSel >= 0, { select(-1) }, detail = { wide ->
        if (wide && api.loadoutSel < 0) Empty(tr("Pick a loadout to edit its name and items."), icon = R.drawable.ic_items) else Loadout(wide, pad) { select(-1) }
    }) { wide ->
        ReorderList(
            "loadout", api.loadouts, api.loadoutsH, PaddingValues(Gutter, pad.calculateTopPadding(), Gutter, pad.calculateBottomPadding()),
            selected = if (wide) api.loadoutSel else -1,
            header = { if (!wide) Note(tr("Pick a loadout to edit its name and items."), Modifier.padding(8.dp, 0.dp, 8.dp, 12.dp)) },
        ) { select(it) }
    }
}

@Composable
private fun Loadout(wide: Boolean, pad: PaddingValues, onClose: () -> Unit) {
    val api = Editor.api
    val focus = LocalFocusManager.current
    val height = tileHeight()
    // what it shows stays while it slides away, no loadout being picked by then
    var k by rememberSaveable { mutableIntStateOf(0) }
    if (api.loadoutSel >= 0) k = api.loadoutSel
    fun move(by: Int) {
        focus.clearFocus()
        api.reorderKey("loadout", k, by)
    }
    Column {
        Row(Modifier.padding(start = if (wide) 24.dp else 4.dp, end = 8.dp, top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            if (!wide) GlyphButton(R.drawable.ic_back, tr("Back"), onClick = onClose)
            Text(tr("Loadout {}", k + 1), Modifier.weight(1f), style = MaterialTheme.typography.titleLargeEmphasized)
            GlyphButton(R.drawable.ic_arrow_up, tr("Move up"), enabled = k > 0) { move(-1) }
            GlyphButton(R.drawable.ic_arrow_down, tr("Move down"), enabled = k < (api.loadouts.lastOrNull()?.last ?: 0)) { move(1) }
        }
        LazyVerticalGrid(
            SlotCells,
            contentPadding = PaddingValues(Gutter, 8.dp, Gutter, pad.calculateBottomPadding()),
            verticalArrangement = Arrangement.spacedBy(8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            item("head", { GridItemSpan(maxLineSpan) }, "head") {
                Column(Modifier.padding(bottom = 4.dp), Arrangement.spacedBy(12.dp)) {
                    Block(Modifier.widthIn(max = 640.dp), key = "loadout:$k") {
                        TextEntry(tr("Loadout name"), api.loadoutName) { api.setLoadoutName(it) }
                        Was(api.loadoutWas, "loadout:$k")
                    }
                    Note(tr("The 32 pouch positions the loadout fills, with the counts it takes from the box."), Modifier.padding(horizontal = 4.dp))
                }
            }
            tiles(api.loadoutSlots, height, "") { editSlot(it, LOADOUTS) }
        }
    }
}
