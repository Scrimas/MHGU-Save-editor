package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedListItem
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TriStateCheckbox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Confidence
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.FillCat
import io.github.scrimas.mhgusaveeditor.bridge.FillItem
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.Chips
import io.github.scrimas.mhgusaveeditor.ui.ConfidenceLabel
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.FullScreen
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.MediumFrom
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.Segments
import io.github.scrimas.mhgusaveeditor.ui.ownColors

/** Fill box: whole categories of items, or single ones, into the box's empty slots (views/fill_ui.rs). */
@Composable
fun FillSheet() {
    val api = Editor.api
    // the categories open below themselves: the editor's compact view
    LaunchedEffect(api.fillOpen) { if (api.fillOpen && !api.fillCompact) api.fillSetCompact(true) }
    FullScreen(api.fillOpen, { api.fillOpen = false }, title = tr("Fill the item box"), bottom = { Bottom() }) { pad ->
        val list = rememberLazyListState()
        LaunchedEffect(api.fillTab) { list.scrollToItem(0) }
        val cats = api.fillCats
        // a category, then its items when it is open
        val rows = remember(cats) { cats.flatMap { c -> listOf<Pair<FillCat, FillItem?>>(c to null) + c.items.map { c to it } } }
        val motion = MaterialTheme.motionScheme
        Column(Modifier.padding(pad)) {
            Chips(Modifier.padding(vertical = 4.dp)) {
                api.fillTabs.forEachIndexed { i, t -> Chip(if (t.badge.isEmpty()) t.name else "${t.name} · ${t.badge}", i == api.fillTab) { api.fillSelectTab(i) } }
            }
            LazyColumn(Modifier.weight(1f), list, PaddingValues(Gutter, 4.dp, Gutter, 24.dp), verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) {
                item("head") {
                    Column(Modifier.padding(8.dp, 0.dp, 8.dp, 12.dp), Arrangement.spacedBy(8.dp)) {
                        Note(tr("Puts the items you pick into empty slots, one stack each: whole categories, or single items. Items already in the box are left out."))
                        Note(tr("Tick a whole category, or open it to pick single items."))
                        Note(tr("Staged: undo it in Review until you write."))
                        ConfidenceLabel(Confidence.Confirmed)
                    }
                }
                items(rows.size, { i -> rows[i].let { (c, item) -> if (item == null) c.key else "${c.key}/${item.id}" } }, { rows[it].second == null }) { i ->
                    val (c, item) = rows[i]
                    Box(Modifier.animateItem(motion.defaultEffectsSpec(), motion.defaultSpatialSpec(), motion.fastEffectsSpec())) {
                        if (item == null) Category(c, i, rows.size) else Item(item, i, rows.size)
                    }
                }
            }
        }
    }
}

/** A category: its box picks all it can add, the rest of the row opens it. */
@Composable
private fun Category(c: FillCat, index: Int, count: Int) {
    val api = Editor.api
    val turn by animateFloatAsState(if (c.open) 180f else 0f, MaterialTheme.motionScheme.fastSpatialSpec(), label = "chevron")
    SegmentedListItem(
        { api.fillOpenCat(c.key) }, ListItemDefaults.segmentedShapes(index, count),
        leadingContent = {
            TriStateCheckbox(
                if (c.checked) ToggleableState.On else if (c.partial) ToggleableState.Indeterminate else ToggleableState.Off,
                { api.fillToggleCat(c.key) }, Modifier.semantics { contentDescription = c.name }, c.enabled,
            )
        },
        trailingContent = { Glyph(R.drawable.ic_chevron_down, if (c.open) tr("Close") else tr("Open"), Modifier.rotate(turn)) },
        supportingContent = {
            Column {
                if (c.sub.isNotEmpty()) Text(c.sub)
                Text(
                    c.status, style = MaterialTheme.typography.labelLarge,
                    color = when (c.tone) {
                        1 -> ownColors.confirmed
                        2 -> MaterialTheme.colorScheme.error
                        else -> MaterialTheme.colorScheme.primary
                    },
                )
            }
        },
        colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceBright),
    ) { Text(c.name, Modifier.alpha(if (c.done) 0.6f else 1f)) }
}

@Composable
private fun Item(item: FillItem, index: Int, count: Int) {
    val api = Editor.api
    val end = if (item.have) tr("in the box") else if (item.on) "×${api.fillCount}" else ""
    Entry(
        item.name, Modifier.padding(start = 24.dp).semantics { role = Role.Checkbox }, index, count, selected = item.on, enabled = item.enabled,
        leading = { Checkbox(item.on || item.have, null, enabled = item.enabled) },
        trailing = if (end.isEmpty()) null else ({ Text(end) }),
    ) { api.fillToggleItem(item.id) }
}

/** What the box would hold, the count of each stack, and the Fill action; in two columns when wide. */
@Composable
private fun Bottom() {
    Surface(shape = RoundedCornerShape(topStart = 28.dp, topEnd = 28.dp), color = MaterialTheme.colorScheme.surfaceBright) {
        BoxWithConstraints(Modifier.navigationBarsPadding().padding(24.dp, 16.dp)) {
            if (maxWidth >= MediumFrom) {
                Row(horizontalArrangement = Arrangement.spacedBy(32.dp), verticalAlignment = Alignment.CenterVertically) {
                    Usage(Modifier.weight(1f))
                    Controls(Modifier.weight(1f))
                }
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Usage()
                    Controls()
                }
            }
        }
    }
}

/** The box's slots: used, picked, staying free. */
@Composable
private fun Usage(modifier: Modifier = Modifier) {
    val api = Editor.api
    val colors = MaterialTheme.colorScheme
    val parts = listOf(colors.outline, colors.primary, colors.secondaryContainer)
    val slots = api.fillSlots.coerceAtLeast(1).toFloat()
    val taken by animateFloatAsState((api.fillUsed + api.fillPicked) / slots, MaterialTheme.motionScheme.defaultSpatialSpec(), label = "picked")
    Column(modifier, Arrangement.spacedBy(8.dp)) {
        Box(Modifier.fillMaxWidth().height(12.dp).clip(CircleShape).background(parts[2])) {
            Box(Modifier.fillMaxWidth(taken.coerceIn(0f, 1f)).fillMaxHeight().background(parts[1], CircleShape))
            Box(Modifier.fillMaxWidth(api.fillUsed / slots).fillMaxHeight().background(parts[0], CircleShape))
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            api.fillLegend.forEachIndexed { i, text ->
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                    // (the last is the box's size, no part of the bar)
                    parts.getOrNull(i)?.let { Box(Modifier.size(8.dp).background(it, CircleShape)) }
                    Text(text, color = colors.onSurfaceVariant, style = MaterialTheme.typography.labelMedium)
                }
            }
        }
    }
}

@Composable
private fun Controls(modifier: Modifier = Modifier) {
    val api = Editor.api
    val counts = listOf(1, 10, 99)
    Column(modifier, Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(tr("Count"), style = MaterialTheme.typography.titleSmallEmphasized)
            Segments(counts.map { "×$it" }, counts.indexOf(api.fillCount), Modifier.weight(1f)) { api.fillSetCount(counts[it]) }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            TextButton({ api.fillClear() }, ButtonDefaults.shapes(), enabled = api.fillPicked > 0) { Text(tr("Clear")) }
            Button({ api.fillApply() }, ButtonDefaults.shapes(), Modifier.weight(1f), api.fillPicked > 0) { Text(api.fillAction) }
        }
    }
}
