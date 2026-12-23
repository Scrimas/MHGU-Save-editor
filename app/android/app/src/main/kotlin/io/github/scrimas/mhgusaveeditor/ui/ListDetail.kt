package io.github.scrimas.mhgusaveeditor.ui

import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp

/**
 * A list and the entry picked in it: side by side in a wide window ([wide] true), one over the
 * other on a phone, where [open] shows the detail and Back calls [onClose].
 */
@Composable
fun ListDetail(open: Boolean, onClose: () -> Unit, modifier: Modifier = Modifier, detail: @Composable (wide: Boolean) -> Unit, list: @Composable (wide: Boolean) -> Unit) {
    BoxWithConstraints(modifier.fillMaxSize()) {
        val width = maxWidth
        if (width >= ExpandedFrom) {
            Row {
                Box(Modifier.width((width * 0.42f).coerceIn(340.dp, 480.dp)).fillMaxHeight()) { list(true) }
                Surface(Modifier.weight(1f).fillMaxHeight().padding(end = Gutter, bottom = Gutter), MaterialTheme.shapes.extraLarge, MaterialTheme.colorScheme.surfaceContainerLow) { detail(true) }
            }
        } else {
            // (its search is under the detail: the bars around alone slide away with it)
            CompositionLocalProvider(LocalPlace provides if (open) "" else LocalPlace.current) { list(false) }
            val chrome = LocalChrome.current
            LaunchedEffect(open) { chrome.show() }
            Layer(open, onClose) {
                // over its list, a detail does not swipe to the next tab
                Box(Modifier.pointerInput(Unit) { detectHorizontalDragGestures { change, _ -> change.consume() } }) { detail(false) }
            }
        }
    }
}
