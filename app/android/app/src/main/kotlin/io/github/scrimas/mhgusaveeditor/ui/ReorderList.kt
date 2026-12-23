package io.github.scrimas.mhgusaveeditor.ui

import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.snap
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.SlotRow
import io.github.scrimas.mhgusaveeditor.bridge.tr
import kotlinx.coroutines.isActive

/**
 * The lists a long press reorders: My Sets, Palico sets, item loadouts ([list] "myset",
 * "palset", "loadout"). The editor places the rows (app/gui/src/views/reorder.rs): each keeps
 * its record and sits at its `y`, and runs of unused slots are folded into one row. While a
 * used row is lifted every slot shows, the empty ones thin, and the others slide to where the
 * drop would put them; the drop is one edit.
 */
@Composable
fun ReorderList(list: String, rows: List<SlotRow>, total: Float, pad: PaddingValues, selected: Int = -1, scroll: ScrollState = rememberScrollState(), header: @Composable () -> Unit = {}, onPick: (Int) -> Unit) {
    val api = Editor.api
    val density = LocalDensity.current.density
    val haptic = LocalHapticFeedback.current
    // the row lifted (its place in `rows`), its top in dp
    var held by remember { mutableIntStateOf(-1) }
    var top by remember { mutableFloatStateOf(0f) }
    // its top before the runs above it opened or folded: the view then moves with it, once
    var moving by remember { mutableStateOf<Float?>(null) }
    var areaTop by remember { mutableFloatStateOf(0f) }
    val seen = remember { object { var rows = rows } }
    SideEffect {
        val from = moving
        val row = rows.getOrNull(held)
        if (rows !== seen.rows && from != null && row != null) {
            scroll.dispatchRawDelta((row.y - from) * density)
            top += row.y - from
            moving = null
        }
        seen.rows = rows
    }
    BoxWithConstraints(Modifier.fillMaxSize().clipToBounds()) {
        val view = maxHeight.value
        // near the top or the bottom the list scrolls, faster the closer the row
        LaunchedEffect(held, view) {
            while (held >= 0 && isActive) {
                withFrameNanos { }
                val y = areaTop + top - scroll.value / density
                val by = when {
                    y < 24 -> (y - 24) / 6
                    y + ROW > view - 72 -> (y + ROW - view + 72) / 6
                    else -> 0f
                }
                val went = scroll.dispatchRawDelta(by * density) / density
                if (went != 0f) {
                    top = (top + went).coerceIn(0f, (total - ROW).coerceAtLeast(0f))
                    api.reorderDrag(list, top)
                }
            }
        }
        Column(Modifier.verticalScroll(scroll, enabled = held < 0).padding(pad)) {
            header()
            Box(Modifier.fillMaxWidth().height(total.dp).onPlaced { areaTop = it.positionInParent().y / density }) {
                rows.forEachIndexed { i, r ->
                    Slot(
                        r, i == held, if (i == held) top else r.y, total, held >= 0, selected in r.first..r.last,
                        Modifier
                            .semantics {
                                if (r.used && !r.run) customActions = listOf(
                                    CustomAccessibilityAction(tr("Move up")) { api.reorderKey(list, r.first, -1); true },
                                    CustomAccessibilityAction(tr("Move down")) { api.reorderKey(list, r.first, 1); true },
                                )
                            }
                            .clickable { onPick(r.first) }
                            .pointerInput(r.first, r.used, r.run) {
                                if (!r.used || r.run) return@pointerInput
                                fun drop() {
                                    // the runs fold again: the row stays where the finger left it
                                    moving = rows.getOrNull(held)?.y
                                    api.reorderDrop(list)
                                    held = -1
                                }
                                detectDragGesturesAfterLongPress(
                                    onDragStart = {
                                        haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                        top = r.y
                                        moving = r.y
                                        held = i
                                        api.reorderStart(list, r.first)
                                    },
                                    onDragEnd = ::drop,
                                    onDragCancel = ::drop,
                                ) { change, by ->
                                    change.consume()
                                    top = (top + by.y / density).coerceAtLeast(0f)
                                    api.reorderDrag(list, top)
                                }
                            },
                    )
                }
            }
        }
    }
}

/** A row's height, with the 2 dp under it (reorder.rs). */
private const val ROW = 66f

@Composable
private fun Slot(r: SlotRow, lifted: Boolean, y: Float, total: Float, dragging: Boolean, selected: Boolean, touch: Modifier) {
    val motion = MaterialTheme.motionScheme
    val at by animateDpAsState(y.dp, if (lifted) snap() else motion.fastSpatialSpec(), "place")
    val haptic = LocalHapticFeedback.current
    // the place it would take is told under the finger
    LaunchedEffect(r.num) { if (lifted) haptic.performHapticFeedback(HapticFeedbackType.SegmentTick) }
    if (r.h <= 0.5f) return
    val big = 16.dp
    val small = 4.dp
    val first = lifted || y < 1
    val last = lifted || y + r.h > total - 1
    val colors = MaterialTheme.colorScheme
    Surface(
        Modifier.fillMaxWidth().offset { androidx.compose.ui.unit.IntOffset(0, at.roundToPx()) }.zIndex(if (lifted) 1f else 0f).height((r.h - 2).dp),
        RoundedCornerShape(if (first) big else small, if (first) big else small, if (last) big else small, if (last) big else small),
        if (lifted) colors.tertiaryContainer else if (selected) colors.secondaryContainer else colors.surfaceBright,
        shadowElevation = if (lifted) 8.dp else 0.dp,
    ) {
        Row(touch.padding(start = 16.dp, end = 12.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
            Text(r.num, Modifier.widthIn(min = 28.dp), if (r.moved) colors.primary else colors.onSurfaceVariant, style = MaterialTheme.typography.labelLarge)
            Column(Modifier.weight(1f)) {
                Text(
                    r.name, color = if (r.used) colors.onSurface else colors.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis,
                    style = if (r.thin) MaterialTheme.typography.bodySmall else MaterialTheme.typography.bodyLarge,
                )
                if (r.sub.isNotEmpty() && !r.thin) Text(r.sub, color = colors.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodySmall)
            }
            if (r.changed && !r.thin) ChangedDot()
            if (!r.thin) Glyph(if (r.used && !r.run) R.drawable.ic_drag else R.drawable.ic_chevron_right, tint = if (dragging && !lifted) colors.outlineVariant else colors.onSurfaceVariant)
        }
    }
}
