package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.annotation.DrawableRes
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AssistChip
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.offset
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.ui.Chips
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.ListDetail
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.PageNote
import io.github.scrimas.mhgusaveeditor.ui.SearchField
import io.github.scrimas.mhgusaveeditor.ui.Sheet
import kotlinx.coroutines.delay

// What the pages that are one long list share: Quests, Requests, Collections, Unlocks, Monsters.

/** The first entry of a list: its search, then its filters and bulk actions as chips. */
@Composable
fun ListHead(page: Page, text: String, hint: String, onSearch: (String) -> Unit, chips: @Composable () -> Unit) =
    Column(Modifier.padding(bottom = 8.dp), Arrangement.spacedBy(8.dp)) {
        SearchField(text, hint, Modifier.padding(horizontal = Gutter), onSearch)
        Chips { chips() }
        PageNote(page)
    }

/** A chip that does something, beside the filters. */
@Composable
fun ActionChip(text: String, @DrawableRes icon: Int, onClick: () -> Unit) =
    AssistChip(onClick, { Text(text) }, leadingIcon = { Glyph(icon, modifier = Modifier.size(18.dp)) })

/** Scrolls a list to the field Review opened the page at; [row]: its place, -1 when it is not there. */
@Composable
fun ShowJump(row: () -> Int, to: suspend (Int) -> Unit) {
    val api = Editor.api
    LaunchedEffect(api.jumpSeq) {
        val at = if (api.highlight.isEmpty()) -1 else row()
        if (at >= 0) to(at)
    }
}

/** Scrolls to entry [i], a third down the list. */
suspend fun LazyListState.show(i: Int) {
    scrollToItem(i)
    scrollBy(-layoutInfo.viewportSize.height / 3f)
}

/**
 * A list whose entries open in a sheet, or beside it in a wide window, where the first one is
 * open until another is picked. [id]: what an entry keeps while the list changes around it.
 * [list] gets the entry to mark as open (-1: none) and opens one.
 */
@Composable
fun <T : Any> SheetList(
    rows: List<T>, id: (T) -> Int, title: (T) -> String, sub: (T) -> String, pad: PaddingValues,
    detail: @Composable (T) -> Unit, list: @Composable (open: Int, onOpen: (Int) -> Unit) -> Unit,
) {
    var picked by rememberSaveable { mutableIntStateOf(-1) }
    val found = remember(rows, picked) { rows.firstOrNull { id(it) == picked } }
    var last by remember { mutableStateOf(found) }
    SideEffect { if (found != null) last = found }
    // an edit can take the entry out of a filtered list: its sheet stays a moment on what was set, then closes
    LaunchedEffect(found == null) {
        if (found == null) {
            delay(200)
            picked = -1
        }
    }
    val first = found ?: rows.firstOrNull()
    ListDetail(
        false, {},
        detail = {
            if (first != null) key(id(first)) {
                Column(Modifier.verticalScroll(rememberScrollState()).padding(Gutter).padding(bottom = pad.calculateBottomPadding())) {
                    Text(title(first), Modifier.padding(horizontal = 8.dp), style = MaterialTheme.typography.headlineSmallEmphasized)
                    Note(sub(first), Modifier.padding(horizontal = 8.dp).padding(bottom = 16.dp))
                    detail(first)
                }
            }
        },
    ) { wide ->
        list(if (wide && first != null) id(first) else -1) { picked = it }
        val shown = found ?: last
        Sheet(!wide && picked >= 0, { picked = -1 }, title = shown?.let(title) ?: "", sub = shown?.let(sub) ?: "") {
            Column(Modifier.weight(1f, false).verticalScroll(rememberScrollState()).padding(horizontal = Gutter).padding(bottom = 24.dp)) {
                if (shown != null) detail(shown)
            }
        }
    }
}

/**
 * Short entries under their [head]: one segmented list, or cards in columns where the window has
 * room for them; [entry] gets its index and count for `Entry`. [jump]: the entry to scroll to
 * when Review opened the page at it, -1 for none. [empty]: what it says without entries.
 */
@Composable
fun <T> EntryGrid(
    rows: List<T>, id: (T) -> Any, pad: PaddingValues, empty: String, jump: () -> Int = { -1 },
    head: @Composable () -> Unit, entry: @Composable (index: Int, count: Int, row: T) -> Unit,
) = BoxWithConstraints {
    val gap = 8.dp
    val columns = ((maxWidth - Gutter * 2 + gap) / (320.dp + gap)).toInt().coerceAtLeast(1)
    val state = rememberLazyGridState()
    ShowJump(jump) {
        state.scrollToItem(it + 1)
        state.scrollBy(-state.layoutInfo.viewportSize.height / 3f)
    }
    LazyVerticalGrid(
        GridCells.Fixed(columns), state = state,
        contentPadding = PaddingValues(Gutter, pad.calculateTopPadding(), Gutter, pad.calculateBottomPadding()),
        verticalArrangement = Arrangement.spacedBy(if (columns == 1) ListItemDefaults.SegmentedGap else gap),
        horizontalArrangement = Arrangement.spacedBy(gap),
    ) {
        item("head", { GridItemSpan(maxLineSpan) }, "head") { Column(Modifier.pastGutter()) { head() } }
        if (rows.isEmpty()) item("empty", { GridItemSpan(maxLineSpan) }, "empty") { Empty(empty) }
        items(rows.size, { id(rows[it]) }, contentType = { "entry" }) { i -> if (columns == 1) entry(i, rows.size, rows[i]) else entry(0, 1, rows[i]) }
    }
}

/** Takes the grid's side margins back: the head's chips scroll to the window's edges. */
private fun Modifier.pastGutter() = layout { content, limits ->
    val side = Gutter.roundToPx()
    val placed = content.measure(limits.offset(2 * side))
    layout(limits.maxWidth, placed.height) { placed.place(-side, 0) }
}
