package io.github.scrimas.mhgusaveeditor.ui

import androidx.compose.animation.core.AnimationSpec
import androidx.compose.animation.core.animate
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.Velocity
import kotlin.math.roundToInt

/**
 * What stands around a page, out of the way while it scrolls: going down, the top bar, the
 * page's search and the navigation bar slide off and leave the screen to the list (the tabs
 * stay); going up, from anywhere, they come back.
 *
 * [bar]: the top bar's height once collapsed, in pixels. The parts above the list give up as
 * much height as the finger moved, so the list follows it exactly.
 */
@Stable
class Chrome(private val bar: Float, private val settling: AnimationSpec<Float>) : NestedScrollConnection {
    private var hidden by mutableFloatStateOf(0f)

    /** The searches standing over the lists, by the place of the strip they are on. */
    private val searches = mutableStateMapOf<String, Int>()

    /** The place shown. */
    var live by mutableStateOf("")

    /** The large title is still open: it folds first. */
    var titleOpen: () -> Boolean = { false }

    private val limit get() = bar + (searches[live] ?: 0)

    /** 0 when all of it shows, 1 when it is away. */
    val away get() = (hidden / limit).coerceIn(0f, 1f)

    /** The list has the screen: the Review button is down to its icon. */
    val small by derivedStateOf { away > 0.5f }

    fun search(place: String, height: Int) {
        if (searches[place] != height) searches[place] = height
    }

    fun noSearch(place: String) {
        searches.remove(place)
    }

    override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
        if (available.y < 0 && titleOpen()) return Offset.Zero
        val before = hidden
        hidden = (hidden - available.y).coerceIn(0f, limit)
        return Offset(0f, before - hidden)
    }

    // never left halfway
    override suspend fun onPostFling(consumed: Velocity, available: Velocity): Velocity {
        if (away > 0f && away < 1f) slide(if (away < 0.5f) 0f else limit)
        return Velocity.Zero
    }

    /** Brings it all back; [moved] gets by how much, step by step. */
    suspend fun show(moved: (Float) -> Unit = {}) = slide(0f, moved)

    private suspend fun slide(to: Float, moved: (Float) -> Unit = {}) {
        if (hidden != to) animate(hidden, to, animationSpec = settling) { v, _ ->
            moved(hidden - v)
            hidden = v
        }
    }
}

val LocalChrome = staticCompositionLocalOf<Chrome> { error("no chrome") }

/** The place of the strip a page is drawn for (Nav.kt). */
val LocalPlace = compositionLocalOf { "" }

/** A part above the list: it slides up, under what is above it. */
fun Modifier.slidesUp(chrome: Chrome) = clipToBounds().layout { part, room ->
    val placed = part.measure(room)
    val gone = (placed.height * chrome.away).roundToInt()
    layout(placed.width, placed.height - gone) { placed.place(0, -gone) }
}

/** The navigation bar: it slides down. */
fun Modifier.slidesDown(chrome: Chrome) = clipToBounds().layout { part, room ->
    val placed = part.measure(room)
    layout(placed.width, placed.height - (placed.height * chrome.away).roundToInt()) { placed.place(0, 0) }
}

/** The search over a page's list. */
@Composable
fun ListSearch(content: @Composable () -> Unit) {
    val chrome = LocalChrome.current
    val place = LocalPlace.current
    DisposableEffect(place) { onDispose { chrome.noSearch(place) } }
    Box(
        Modifier.slidesUp(chrome).layout { search, room ->
            val placed = search.measure(room)
            chrome.search(place, placed.height)
            layout(placed.width, placed.height) { placed.place(0, 0) }
        },
    ) { content() }
}
