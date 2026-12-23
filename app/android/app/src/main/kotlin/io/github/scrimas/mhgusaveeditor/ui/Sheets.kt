package io.github.scrimas.mhgusaveeditor.ui

import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MediumFlexibleTopAppBar
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.tr
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.launch

/**
 * What is open over the pages: sheets, dialogs and full screens, the last one on top. Any code
 * opens one with [over]; its content is a [Sheet], [Ask] or [FullScreen], which closes with
 * `close()` and leaves the stack once it is out of sight. Back closes the top one by itself.
 */
class Overlay internal constructor(internal val content: @Composable Overlay.() -> Unit) {
    var visible by mutableStateOf(true)
        private set

    fun close() {
        visible = false
    }

    internal fun gone() {
        overlays.remove(this)
    }
}

private val overlays = mutableStateListOf<Overlay>()

fun over(content: @Composable Overlay.() -> Unit) {
    overlays.add(Overlay(content))
}

@Composable
fun Overlays() {
    for (o in overlays.toList()) key(o) { o.content(o) }
}

@Composable
fun Overlay.Sheet(title: String = "", sub: String = "", actions: @Composable RowScope.() -> Unit = {}, content: @Composable ColumnScope.() -> Unit) =
    Sheet(visible, ::close, ::gone, title, sub, actions, content = content)

@Composable
fun Overlay.FullScreen(title: String, sub: String = "", actions: @Composable RowScope.() -> Unit = {}, bottom: @Composable () -> Unit = {}, content: @Composable (PaddingValues) -> Unit) =
    FullScreen(visible, ::close, ::gone, title, sub, actions, bottom, content)

/**
 * A bottom sheet, shown while [visible] (it slides out when that ends). The content is not
 * padded and does not scroll by itself: a long one is a LazyColumn or a scrolling Column.
 * [foot] stays under it. Messages stand over the content, whose rows never move for them.
 */
@Composable
fun Sheet(
    visible: Boolean, onClose: () -> Unit, onGone: () -> Unit = {}, title: String = "", sub: String = "",
    actions: @Composable RowScope.() -> Unit = {}, foot: @Composable () -> Unit = {}, content: @Composable ColumnScope.() -> Unit,
) {
    val state = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    var there by remember { mutableStateOf(false) }
    LaunchedEffect(visible) {
        if (visible) {
            there = true
        } else if (there) {
            state.hide()
            there = false
            onGone()
        }
    }
    if (!there) return
    ModalBottomSheet(onClose, sheetState = state, containerColor = MaterialTheme.colorScheme.surfaceContainerLow) {
        if (title.isNotEmpty()) {
            Row(Modifier.fillMaxWidth().padding(start = 24.dp, end = 12.dp, bottom = 12.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(title, style = MaterialTheme.typography.headlineSmallEmphasized)
                    Note(sub)
                }
                actions()
            }
        }
        Box(Modifier.weight(1f, false)) {
            Column { content() }
            SheetSnack(Modifier.align(Alignment.BottomCenter))
        }
        foot()
    }
}

/** A question with two answers. */
@Composable
fun Ask(visible: Boolean, onClose: () -> Unit, title: String, text: String, yes: String, onYes: () -> Unit) {
    if (!visible) return
    AlertDialog(
        onClose,
        { Button({ onClose(); onYes() }) { Text(yes) } },
        dismissButton = { TextButton(onClose) { Text(tr("Cancel")) } },
        title = { Text(title) },
        text = { Text(text) },
    )
}

/** [Ask] from anywhere. */
fun ask(title: String, text: String, yes: String, onYes: () -> Unit) = over {
    Ask(visible, { close(); gone() }, title, text, yes, onYes)
}

/** A screen over everything, with its own top bar; Back shrinks it as the finger moves. */
@Composable
fun FullScreen(
    visible: Boolean, onClose: () -> Unit, onGone: () -> Unit = {}, title: String, sub: String = "",
    actions: @Composable RowScope.() -> Unit = {}, bottom: @Composable () -> Unit = {}, content: @Composable (PaddingValues) -> Unit,
) = Layer(visible, onClose, onGone) {
    val bar = TopAppBarDefaults.exitUntilCollapsedScrollBehavior()
    Scaffold(
        Modifier.nestedScroll(bar.nestedScrollConnection),
        topBar = {
            MediumFlexibleTopAppBar(
                { Text(title) },
                subtitle = if (sub.isEmpty()) null else ({ Text(sub) }),
                navigationIcon = { GlyphButton(R.drawable.ic_back, tr("Back"), onClick = onClose) },
                actions = actions,
                colors = TopAppBarDefaults.topAppBarColors(pageColor, pageColor),
                scrollBehavior = bar,
            )
        },
        bottomBar = bottom,
        containerColor = pageColor,
        content = content,
    )
}

/** The way in and out of a full screen or a detail view, and Back's preview of leaving it. */
@Composable
fun Layer(visible: Boolean, onClose: () -> Unit, onGone: () -> Unit = {}, content: @Composable () -> Unit) {
    val motion = MaterialTheme.motionScheme
    var there by remember { mutableStateOf(false) }
    LaunchedEffect(visible) { there = visible }
    AnimatedVisibility(
        there,
        enter = slideInHorizontally(motion.defaultSpatialSpec()) { it / 3 } + fadeIn(motion.defaultEffectsSpec()),
        exit = slideOutHorizontally(motion.defaultSpatialSpec()) { it / 3 } + fadeOut(motion.fastEffectsSpec()),
    ) {
        androidx.compose.runtime.DisposableEffect(Unit) { onDispose(onGone) }
        BackPreview(there, onClose) { Surface(Modifier.fillMaxSize(), color = pageColor) { content() } }
    }
}

/** Shrinks [content] toward the edge a back gesture started from, then calls [onBack]. */
@Composable
fun BackPreview(enabled: Boolean, onBack: () -> Unit, content: @Composable () -> Unit) {
    val p = remember { Animatable(0f) }
    var side by remember { mutableFloatStateOf(1f) }
    val scope = rememberCoroutineScope()
    val settle = MaterialTheme.motionScheme.fastSpatialSpec<Float>()
    PredictiveBackHandler(enabled) { events ->
        try {
            events.collect {
                side = if (it.swipeEdge == androidx.activity.BackEventCompat.EDGE_RIGHT) -1f else 1f
                p.snapTo(it.progress)
            }
            onBack()
            scope.launch { p.animateTo(0f, settle) }
        } catch (e: CancellationException) {
            scope.launch { p.animateTo(0f, settle) }
            throw e
        }
    }
    Box(
        Modifier.graphicsLayer {
            val s = 1 - 0.1f * p.value
            scaleX = s
            scaleY = s
            translationX = side * 24.dp.toPx() * p.value
            shape = RoundedCornerShape((32 * p.value).dp)
            clip = p.value > 0
        },
    ) { content() }
}

/** The list of a setting's choices, with a search when it is long. [onPick] gets the index. */
fun choose(title: String, options: List<String>, value: Int, onPick: (Int) -> Unit) = over {
    Sheet(title) {
        var text by remember { mutableStateOf("") }
        var shown by remember { mutableStateOf(options.indices.toList()) }
        // (the editor's search: it finds "ladybug" in "Ladybug", "epee" in "Épée")
        LaunchedEffect(text) { shown = if (text.isBlank()) options.indices.toList() else Editor.api.filterChoices(options, text) }
        if (options.size > 12) SearchField(text, tr("Search"), Modifier.padding(horizontal = Gutter).padding(bottom = 12.dp)) { text = it }
        val state = rememberLazyListState((value - 3).coerceAtLeast(0))
        LazyColumn(state = state, contentPadding = PaddingValues(bottom = 24.dp)) {
            if (shown.isEmpty()) item { Empty(tr("Nothing found")) }
            entries(shown, { it }) { i, o ->
                Entry(options[o], index = i, count = shown.size, selected = o == value, leading = { RadioButton(o == value, null) }) {
                    close()
                    if (o != value) onPick(o)
                }
            }
        }
    }
}

/** Actions in a sheet: each an icon, its name and what it does. */
class Action(val icon: Int, val title: String, val sub: String = "", val run: () -> Unit)

fun actions(title: String, list: List<Action>) = over {
    Sheet(title) {
        Column(Modifier.padding(horizontal = Gutter).padding(bottom = 24.dp), Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) {
            list.forEachIndexed { i, a ->
                Entry(a.title, index = i, count = list.size, sub = a.sub, leading = { ShapeIcon(a.icon) }) {
                    close()
                    a.run()
                }
            }
        }
    }
}
