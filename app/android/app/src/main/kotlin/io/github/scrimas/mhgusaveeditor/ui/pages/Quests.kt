package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FloatingToolbarDefaults
import androidx.compose.material3.HorizontalFloatingToolbar
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.ArenaRow
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.HistoryRow
import io.github.scrimas.mhgusaveeditor.bridge.QuestRow
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.CheckEntry
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.LocalChrome
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.NumberEntry
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.ShapeIcon
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.Was
import io.github.scrimas.mhgusaveeditor.ui.entries

/** Quests: a tab per category, then the Arena records and the Guild Card's history log. */
@Composable
fun QuestsPage(tab: Int, api: Api, pad: PaddingValues) {
    val tabs = Editor.api.questTabs.size
    when (tab) {
        tabs - 2 -> ArenaRecords(api, pad)
        tabs - 1 -> History(api.questLog, pad)
        else -> QuestList(api, pad)
    }
}

private fun title(q: QuestRow) = if (q.prowler) tr("{}  (Prowler)", q.name) else q.name

private fun number(q: QuestRow) = if (q.sub.isEmpty()) "#${q.id}" else "#${q.id} · ${q.sub}"

@Composable
private fun QuestList(api: Api, pad: PaddingValues) {
    val shared = Editor.api
    val rows = api.quests
    val quests = remember(rows) { rows.filter { !it.header } }
    val places = remember(rows) { places(rows) }
    val selecting = shared.questSelecting
    val missing = shared.questMissing
    SheetList(quests, { it.index }, ::title, ::number, pad, { QuestMarks(it) }) { open, onOpen ->
        val state = rememberLazyListState()
        if (api === shared) ShowJump({ api.jumpRow }) { state.show(it + 1) }
        // the bars come back with the number selected; the quests stay under the finger
        val chrome = LocalChrome.current
        if (selecting) LaunchedEffect(Unit) { chrome.show { state.dispatchRawDelta(it) } }
        LazyColumn(Modifier.dragSelect(state, rows), state, pad) {
            item("head", "head") {
                ListHead(Page.Quests, shared.questSearch, tr("Search quests by name or number"), {
                    shared.questSearch = it
                    shared.filterQuests()
                }) {
                    Chip(tr("Missing only"), missing) {
                        shared.questMissing = !missing
                        shared.filterQuests()
                    }
                    // (holding a quest starts it too)
                    if (!selecting) ActionChip(tr("Select"), R.drawable.ic_select) { shared.questSelecting = true }
                }
            }
            if (rows.isEmpty()) item("empty", "empty") { Empty(if (missing) tr("Every quest here is cleared.") else tr("No quest matches the search.")) }
            items(rows.size, { i -> rows[i].let { if (it.header) it.group else it.index } }, { if (rows[it].header) "header" else "quest" }) { i ->
                val q = rows[i]
                if (q.header) {
                    Heading("${q.name} · ${q.count}", Modifier.padding(horizontal = Gutter)) {
                        if (selecting) TextButton({ shared.questSelectGroup(q.group) }, ButtonDefaults.shapes()) { Text(tr("Select all")) }
                        else if (q.action.isNotEmpty()) TextButton({ shared.questBulk(q.group) }, ButtonDefaults.shapes()) { Text(q.action) }
                    }
                } else {
                    Box(Modifier.padding(horizontal = Gutter).padding(bottom = ListItemDefaults.SegmentedGap)) {
                        QuestEntry(q, places[i].first, places[i].second, selecting, q.index == open) { onOpen(q.index) }
                    }
                }
            }
        }
    }
}

/** Each row's index in its group, and the group's size (what shapes the entries). */
private fun places(rows: List<QuestRow>): List<Pair<Int, Int>> {
    val places = ArrayList<Pair<Int, Int>>(rows.size)
    var i = 0
    while (i < rows.size) {
        val n = if (rows[i].header) 1 else (i + 1..rows.lastIndex).firstOrNull { rows[it].header }?.minus(i) ?: (rows.size - i)
        repeat(n) { places.add(it to n) }
        i += n
    }
    return places
}

@Composable
private fun QuestEntry(q: QuestRow, index: Int, count: Int, selecting: Boolean, open: Boolean, onOpen: () -> Unit) {
    val api = Editor.api
    val colors = MaterialTheme.colorScheme
    Entry(
        title(q), index = index, count = count,
        sub = listOfNotNull(number(q), tr("Seen").takeIf { q.seen }, tr("Failed").takeIf { q.failed }).joinToString(" · "),
        subColor = if (q.locked) colors.error else Color.Unspecified,
        was = q.was, key = "quest:${q.index}", changed = q.changed, selected = if (selecting) q.selected else open,
        leading = {
            if (selecting) SelectMark(q.selected)
            else Checkbox(q.cleared, { api.setQuest(q.index, "cleared", it) }, Modifier.semantics { contentDescription = tr("Cleared: {}", q.name) })
        },
        trailing = if (!selecting) null else ({
            Text(
                if (q.cleared) tr("Cleared") else tr("Not cleared"), Modifier.widthIn(max = 88.dp),
                if (q.cleared) colors.primary else colors.onSurfaceVariant, style = MaterialTheme.typography.labelMedium,
            )
        }),
    ) { if (selecting) api.questSelect(q.index, !q.selected) else onOpen() }
}

/** Whether a quest is selected: a ring, or a filled badge that springs out of it. */
@Composable
private fun SelectMark(on: Boolean) {
    val scale by animateFloatAsState(if (on) 1f else 0f, MaterialTheme.motionScheme.fastSpatialSpec(), label = "select")
    val colors = MaterialTheme.colorScheme
    Box(Modifier.size(48.dp), Alignment.Center) {
        if (!on) Box(Modifier.size(28.dp).border(2.dp, colors.outline, CircleShape))
        Box(
            Modifier.size(36.dp).graphicsLayer {
                scaleX = scale
                scaleY = scale
            }.clip(MaterialShapes.Cookie9Sided.toShape()).background(colors.primary),
            Alignment.Center,
        ) { Glyph(R.drawable.ic_check, modifier = Modifier.size(20.dp), tint = colors.onPrimary) }
    }
}

/**
 * Quests selected by one finger, which held the row [from] of [rows] and goes on over others
 * without letting go: those between the two are selected, and what they were before when it
 * goes back. [rows] are as they were when it started.
 */
private class DragSelect(private val rows: List<QuestRow>, private val from: Int) {
    private var to = from

    init {
        Editor.api.questSelecting = true
        Editor.api.questSelect(rows[from].index, true)
    }

    /** The finger is over row [i]; true when that selected or deselected a quest. */
    fun move(i: Int): Boolean {
        val old = span(to)
        val new = span(i)
        to = i
        val changed = (minOf(old.first, new.first)..maxOf(old.last, new.last)).filter { !rows[it].header && !rows[it].selected && (it in old) != (it in new) }
        changed.forEach { Editor.api.questSelect(rows[it].index, it in new) }
        return changed.isNotEmpty()
    }

    private fun span(i: Int) = minOf(from, i)..maxOf(from, i)
}

/** Holding a quest selects it, and the finger then goes on selecting; near an edge the list scrolls under it. */
@Composable
private fun Modifier.dragSelect(state: LazyListState, rows: List<QuestRow>): Modifier {
    val now by rememberUpdatedState(rows)
    val haptic = LocalHapticFeedback.current
    var drag by remember { mutableStateOf<DragSelect?>(null) }
    var finger by remember { mutableFloatStateOf(0f) }
    // a hold near an edge does not scroll by itself: the finger has to move first
    var moved by remember { mutableStateOf(false) }

    fun follow() {
        val at = finger + state.layoutInfo.viewportStartOffset
        val item = state.layoutInfo.visibleItemsInfo.lastOrNull { it.offset <= at }
        // (the list's first item is its search)
        val row = ((item?.index ?: 0) - 1).coerceIn(0, now.lastIndex)
        if (drag?.move(row) == true) haptic.performHapticFeedback(HapticFeedbackType.SegmentFrequentTick)
    }

    val density = LocalDensity.current
    LaunchedEffect(drag != null) {
        if (drag == null) return@LaunchedEffect
        val edge = with(density) { 72.dp.toPx() }
        val speed = with(density) { 1000.dp.toPx() }
        var last = withFrameNanos { it }
        while (true) {
            val time = withFrameNanos { it }
            val height = state.layoutInfo.viewportSize.height
            // from -1 (up) to 1 (down), faster toward the edge
            val pull = when {
                !moved -> 0f
                finger < edge -> -(1 - finger / edge).coerceAtMost(1f)
                finger > height - edge -> (1 - (height - finger) / edge).coerceAtMost(1f)
                else -> 0f
            }
            if (pull != 0f) {
                state.scrollBy(pull * speed * (time - last) / 1e9f)
                follow()
            }
            last = time
        }
    }
    return pointerInput(state) {
        awaitEachGesture {
            // Watched before the rows see it, and kept from them once the hold starts: letting go is
            // then no tap, moving no scroll and no swipe to the next tab.
            val down = awaitFirstDown(false, PointerEventPass.Initial)
            val held = withTimeoutOrNull(viewConfiguration.longPressTimeoutMillis) {
                do {
                    val changes = awaitPointerEvent(PointerEventPass.Initial).changes
                    val c = changes.singleOrNull()
                } while (c != null && c.pressed && (c.position - down.position).getDistance() < viewConfiguration.touchSlop)
            } == null
            if (!held) return@awaitEachGesture
            val at = down.position.y + state.layoutInfo.viewportStartOffset
            val row = (state.layoutInfo.visibleItemsInfo.firstOrNull { at >= it.offset && at < it.offset + it.size }?.index ?: 0) - 1
            if (now.getOrNull(row)?.header != false) return@awaitEachGesture
            haptic.performHapticFeedback(HapticFeedbackType.LongPress)
            finger = down.position.y
            moved = false
            drag = DragSelect(now, row)
            try {
                while (true) {
                    val event = awaitPointerEvent(PointerEventPass.Initial)
                    event.changes.forEach { it.consume() }
                    val c = event.changes.firstOrNull { it.id == down.id }
                    if (c == null || !c.pressed) break
                    if ((c.position - down.position).getDistance() > viewConfiguration.touchSlop) moved = true
                    finger = c.position.y
                    if (moved) follow()
                }
            } finally {
                drag = null
            }
        }
    }
}

/** What stands in for the navigation bar while quests are selected. */
@Composable
fun QuestSelectionBar() {
    val api = Editor.api
    BackHandler { api.questSelectNone() }
    val any = api.questSelected > 0
    Box(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = Gutter, vertical = 8.dp), Alignment.Center) {
        HorizontalFloatingToolbar(true, colors = FloatingToolbarDefaults.vibrantFloatingToolbarColors()) {
            FilledTonalButton({ api.questMarkSelected(false) }, ButtonDefaults.shapes(), Modifier.weight(1f, false), any) {
                Text(tr("Mark not cleared"), maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            Button({ api.questMarkSelected(true) }, ButtonDefaults.shapes(), Modifier.weight(1f, false).padding(start = 8.dp), any) {
                Text(tr("Mark cleared"), maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}

@Composable
private fun QuestMarks(q: QuestRow) {
    val api = Editor.api
    Entries(3) { i ->
        when (i) {
            0 -> CheckEntry(tr("Cleared"), q.cleared, index = 0, count = 3) { api.setQuest(q.index, "cleared", it) }
            1 -> CheckEntry(tr("Seen"), q.seen, index = 1, count = 3) { api.setQuest(q.index, "seen", it) }
            else -> CheckEntry(tr("Failed"), q.failed, index = 2, count = 3) { api.setQuest(q.index, "failed", it) }
        }
    }
    Column(Modifier.padding(8.dp, 12.dp), Arrangement.spacedBy(8.dp)) {
        Was(q.was, "quest:${q.index}")
        Note(tr("A red line means the quest is not on the board yet and says what unlocks it. Clearing a quest also marks it seen and completes its quest sets, as the game does."))
    }
}

/** "m:ss.hh" */
private fun time(r: ArenaRow) = "${r.minutes}:${r.seconds.toString().padStart(2, '0')}.${r.hundredths.toString().padStart(2, '0')}"

/** The best time and set per Arena quest. */
@Composable
private fun ArenaRecords(api: Api, pad: PaddingValues) {
    val rows = api.arena
    SheetList(rows, { it.index }, { it.quest }, { it.grades }, pad, { ArenaRecord(it) }) { open, onOpen ->
        val state = rememberLazyListState()
        if (api === Editor.api) ShowJump({ rows.indexOfFirst { "arena:${it.index}" == api.highlight } }) { state.show(it + 1) }
        LazyColumn(state = state, contentPadding = pad) {
            item("head", "head") {
                Note(
                    tr("Your best time per Arena quest, as a solo clear with the set picked. The rank follows the time; the Arena Counter's best time follows yours."),
                    Modifier.padding(horizontal = Gutter + 8.dp).padding(bottom = 12.dp),
                )
            }
            entries(rows, { it.index }) { i, r ->
                Entry(
                    r.quest, index = i, count = rows.size, sub = if (r.has) time(r) + " · " + r.sets.getOrElse(r.set) { "—" } else r.grades,
                    was = r.was, key = "arena:${r.index}", selected = r.index == open, leading = { Grade(r) },
                ) { onOpen(r.index) }
            }
        }
    }
}

/** The rank a record earns, S the brightest. */
@Composable
private fun Grade(r: ArenaRow) {
    val colors = MaterialTheme.colorScheme
    val (shape, container) = when {
        !r.has -> CircleShape to colors.surfaceContainerHigh
        r.grade == "S" -> MaterialShapes.Sunny.toShape() to colors.primary
        r.grade == "A" -> MaterialShapes.Cookie9Sided.toShape() to colors.secondaryContainer
        else -> CircleShape to colors.surfaceContainerHighest
    }
    Box(Modifier.size(44.dp).clip(shape).background(container).semantics { contentDescription = tr("Rank") }, Alignment.Center) {
        Text(if (r.has) r.grade else "—", color = if (r.has && r.grade == "S") colors.onPrimary else colors.onSurfaceVariant, style = MaterialTheme.typography.titleMediumEmphasized)
    }
}

@Composable
private fun ArenaRecord(r: ArenaRow) {
    val api = Editor.api
    // the time in 1/100 s
    fun set(minutes: Int = r.minutes, seconds: Int = r.seconds, hundredths: Int = r.hundredths, set: Int = r.set) =
        api.setArena(r.index, set, (minutes * 6000 + seconds * 100 + hundredths).coerceAtLeast(1))
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Surface(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.tertiaryContainer) {
            Row(Modifier.fillMaxWidth().padding(20.dp, 16.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
                Text(if (r.has) time(r) else "—", Modifier.weight(1f), style = MaterialTheme.typography.displaySmallEmphasized)
                if (r.has) TextButton({ api.clearArena(r.index) }, ButtonDefaults.shapes()) { Text(tr("Clear")) }
                Grade(r)
            }
        }
        Entries(4) { i ->
            when (i) {
                0 -> NumberEntry(tr("Minutes"), r.minutes, 49, index = 0, count = 4, limit = 0) { set(minutes = it) }
                1 -> NumberEntry(tr("Seconds"), r.seconds, 59, index = 1, count = 4, limit = 0) { set(seconds = it) }
                2 -> NumberEntry(tr("Hundredths"), r.hundredths, 99, index = 2, count = 4, limit = 0) { set(hundredths = it) }
                else -> ChoiceEntry(tr("Set"), r.sets, r.set, index = 3, count = 4) { set(set = it) }
            }
        }
        Column(Modifier.padding(horizontal = 8.dp)) {
            if (r.warning.isNotEmpty()) Warning(tr("The game cannot make this: {}.", r.warning))
            Was(r.was, "arena:${r.index}")
        }
    }
}

/** The Guild Card's last ten records, read only. */
@Composable
private fun History(rows: List<HistoryRow>, pad: PaddingValues) {
    val colors = MaterialTheme.colorScheme
    LazyColumn(Modifier.widthIn(max = 640.dp), contentPadding = pad) {
        item("head", "head") {
            Note(tr("The last ten records of your Guild Card, newest first, as the game wrote them. Read only."), Modifier.padding(horizontal = Gutter + 8.dp).padding(bottom = 12.dp))
        }
        if (rows.isEmpty()) item("empty", "empty") { Empty(tr("No record yet."), icon = R.drawable.ic_quests) }
        entries(rows) { i, r ->
            Entry(
                r.quest, index = i, count = rows.size, overline = "${r.what} · ${r.date}", sub = r.party,
                leading = {
                    if (r.bad) ShapeIcon(R.drawable.ic_close, container = colors.errorContainer, content = colors.onErrorContainer)
                    else ShapeIcon(R.drawable.ic_check)
                },
            )
        }
    }
}
