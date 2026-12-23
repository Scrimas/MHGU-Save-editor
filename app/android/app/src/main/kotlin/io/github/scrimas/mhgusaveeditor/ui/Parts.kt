package io.github.scrimas.mhgusaveeditor.ui

import androidx.annotation.DrawableRes
import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.LoadingIndicator
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedListItem
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.layout.layout
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Confidence
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.Picture
import io.github.scrimas.mhgusaveeditor.bridge.tr

/** One of the app's own icons (res/drawable/ic_*). [label] "" when the text beside it says it. */
@Composable
fun Glyph(@DrawableRes id: Int, label: String = "", modifier: Modifier = Modifier, tint: Color = androidx.compose.material3.LocalContentColor.current) =
    Icon(painterResource(id), label.ifEmpty { null }, modifier.size(24.dp), tint)

@Composable
fun GlyphButton(@DrawableRes id: Int, label: String, modifier: Modifier = Modifier, enabled: Boolean = true, onClick: () -> Unit) =
    IconButton(onClick, modifier, enabled) { Glyph(id, label) }

/** A picture of the game's, on its dark tile; nothing on it when [picture] is none. */
@Composable
fun GameIcon(picture: Picture, modifier: Modifier = Modifier, size: Dp = 48.dp, shape: Shape = MaterialTheme.shapes.medium) {
    Box(modifier.size(size).clip(shape).background(Tile), Alignment.Center) {
        picture.bitmap?.let { Image(it, null, Modifier.size(size * 0.8f), filterQuality = FilterQuality.Medium) }
    }
}

/** An icon of the app's on a tonal shape, at the start of a list entry. */
@Composable
fun ShapeIcon(
    @DrawableRes id: Int,
    shape: Shape = MaterialShapes.Cookie9Sided.toShape(),
    container: Color = MaterialTheme.colorScheme.secondaryContainer,
    content: Color = MaterialTheme.colorScheme.onSecondaryContainer,
) {
    Box(Modifier.size(40.dp).clip(shape).background(container), Alignment.Center) { Glyph(id, tint = content) }
}

/**
 * An entry of a segmented list (Material 3 Expressive): [index] of [count] rounds its corners;
 * put [ListItemDefaults.SegmentedGap] between entries ([entries] does both).
 *
 * [changed]: it holds a staged edit (a dot). [was]: the value in the file, with an Undo for
 * [key]. [warning]: why the game cannot produce it. [key] also makes it flash when Review
 * opens the page at it.
 */
@Composable
fun Entry(
    title: String,
    modifier: Modifier = Modifier,
    index: Int = 0,
    count: Int = 1,
    sub: String = "",
    overline: String = "",
    was: String = "",
    warning: String = "",
    key: String = "",
    changed: Boolean = was.isNotEmpty(),
    selected: Boolean = false,
    enabled: Boolean = true,
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    subColor: Color = Color.Unspecified,
    onLongClick: (() -> Unit)? = null,
    onClick: (() -> Unit)? = null,
) {
    val container = flash(key, if (selected) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceBright)
    val colors = ListItemDefaults.segmentedColors(containerColor = container, selectedContainerColor = container)
    val shapes = ListItemDefaults.segmentedShapes(index, count)
    val end: (@Composable () -> Unit)? = if (trailing == null && !changed) null else {
        {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (changed) ChangedDot()
                trailing?.invoke()
            }
        }
    }
    val under: (@Composable () -> Unit)? = if (sub.isEmpty() && was.isEmpty() && warning.isEmpty()) null else {
        {
            Column {
                if (sub.isNotEmpty()) Text(sub, color = subColor)
                Warning(warning)
                Was(was, key)
            }
        }
    }
    val over: (@Composable () -> Unit)? = if (overline.isEmpty()) null else ({ Text(overline) })
    if (onClick != null) {
        SegmentedListItem(selected, onClick, shapes, modifier, enabled, leading, end, over, under, onLongClick = onLongClick, colors = colors) { Text(title) }
    } else {
        SegmentedListItem(shapes, modifier, enabled, leading, end, over, under, colors = colors) { Text(title) }
    }
}

/** [Entry]'s surface for a row of its own making (a field, a stepper). */
@Composable
fun Block(modifier: Modifier = Modifier, index: Int = 0, count: Int = 1, key: String = "", padding: PaddingValues = PaddingValues(16.dp, 12.dp), content: @Composable () -> Unit) {
    Surface(modifier.fillMaxWidth(), ListItemDefaults.segmentedShapes(index, count).shape, flash(key, MaterialTheme.colorScheme.surfaceBright)) {
        Column(Modifier.padding(padding), Arrangement.spacedBy(8.dp)) { content() }
    }
}

/** Entries one under the other, outside a lazy list: `n` of them, each told its index. */
@Composable
fun Entries(n: Int, modifier: Modifier = Modifier, entry: @Composable (Int) -> Unit) =
    Column(modifier, Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) { repeat(n) { entry(it) } }

/** Entries of a lazy list, with the gap between them; [key] must be unique in the list. */
inline fun <T> LazyListScope.entries(rows: List<T>, noinline key: ((T) -> Any)? = null, crossinline entry: @Composable (Int, T) -> Unit) =
    items(rows.size, key?.let { k -> { i -> k(rows[i]) } }, { "entry" }) { i ->
        Box(Modifier.padding(horizontal = Gutter).padding(bottom = ListItemDefaults.SegmentedGap)) { entry(i, rows[i]) }
    }

/** A heading over a group of entries. */
@Composable
fun Heading(text: String, modifier: Modifier = Modifier, trailing: @Composable () -> Unit = {}) {
    Row(modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp, top = 12.dp).heightIn(min = 48.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
        Text(text, Modifier.weight(1f), MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleSmallEmphasized)
        trailing()
    }
}

/** A quieter line of text under or between entries. */
@Composable
fun Note(text: String, modifier: Modifier = Modifier, align: TextAlign? = null) {
    if (text.isNotEmpty()) Text(text, modifier, MaterialTheme.colorScheme.onSurfaceVariant, textAlign = align, style = MaterialTheme.typography.bodyMedium)
}

@Composable
fun ChangedDot() = Box(Modifier.size(8.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primary))

/** "was 5 · Undo" under a staged value; nothing without one. */
@Composable
fun Was(was: String, key: String) {
    if (was.isEmpty()) return
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(tr("was {}", was), Modifier.weight(1f, false), MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.bodySmall)
        TextButton({ Editor.api.undoValue(key) }) { Text(tr("Undo")) }
    }
}

/** Why the game cannot produce a value; nothing for "". */
@Composable
fun Warning(text: String, modifier: Modifier = Modifier) {
    if (text.isEmpty()) return
    Row(modifier.padding(top = 2.dp), Arrangement.spacedBy(6.dp)) {
        Icon(painterResource(R.drawable.ic_warning), null, Modifier.padding(top = 1.dp).size(16.dp), MaterialTheme.colorScheme.error)
        Text(text, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
    }
}

/** How sure the editor is of what an edit does in the game: a dot and its word. */
@Composable
fun ConfidenceLabel(level: Confidence) {
    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(8.dp).clip(CircleShape).background(ownColors.of(level)))
        Text(confidenceName(level), color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.labelMedium)
    }
}

fun confidenceName(level: Confidence) = when (level) {
    Confidence.Confirmed -> tr("Confirmed")
    Confidence.Derived -> tr("Derived")
    Confidence.Unresolved -> tr("Unresolved")
}

/** What a list says when it has nothing to show. */
@Composable
fun Empty(title: String, text: String = "", @DrawableRes icon: Int = R.drawable.ic_search, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth().padding(32.dp, 48.dp), Arrangement.spacedBy(12.dp), Alignment.CenterHorizontally) {
        Box(Modifier.size(88.dp).clip(MaterialShapes.Cookie12Sided.toShape()).background(MaterialTheme.colorScheme.tertiaryContainer), Alignment.Center) {
            Glyph(icon, modifier = Modifier.size(36.dp), tint = MaterialTheme.colorScheme.onTertiaryContainer)
        }
        Text(title, style = MaterialTheme.typography.titleMediumEmphasized, textAlign = TextAlign.Center)
        if (text.isNotEmpty()) Text(text, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium, textAlign = TextAlign.Center)
    }
}

@Composable
fun Loading(modifier: Modifier = Modifier) = Box(modifier.fillMaxSize(), Alignment.Center) { LoadingIndicator(Modifier.size(56.dp)) }

/** [base], or the highlight for a moment when Review opened the page at [key]. */
@Composable
fun flash(key: String, base: Color): Color {
    val lit = key.isNotEmpty() && Editor.api.highlight == key
    val color by animateColorAsState(if (lit) MaterialTheme.colorScheme.tertiaryContainer else base, MaterialTheme.motionScheme.slowEffectsSpec(), "flash")
    return color
}

/** An entry with a [bar] under its title and value: how far something is. */
@Composable
fun ProgressEntry(title: String, value: String, index: Int, count: Int, leading: @Composable () -> Unit, onClick: () -> Unit, bar: @Composable () -> Unit) =
    SegmentedListItem(
        onClick, ListItemDefaults.segmentedShapes(index, count), leadingContent = leading,
        supportingContent = { Box(Modifier.padding(top = 6.dp, bottom = 2.dp)) { bar() } },
        colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceBright),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(title, Modifier.weight(1f))
            Text(value, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.labelLarge)
        }
    }

/** As wide as the screen inside a list padded by [Gutter]: a row that scrolls sideways goes under both edges. */
fun Modifier.bleed() = layout { content, room ->
    val side = Gutter.roundToPx()
    val placed = content.measure(room.copy(minWidth = room.maxWidth + 2 * side, maxWidth = room.maxWidth + 2 * side))
    layout(room.maxWidth, placed.height) { placed.place(-side, 0) }
}
