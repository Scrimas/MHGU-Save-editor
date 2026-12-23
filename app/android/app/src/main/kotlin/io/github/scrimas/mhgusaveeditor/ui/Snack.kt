package io.github.scrimas.mhgusaveeditor.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarDefaults
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.tr
import kotlinx.coroutines.delay

private data class Message(val text: String, val sub: String, val action: String, val error: Boolean, val act: () -> Unit)

/** The editor's message, else "Added to Review" for a moment after an edit. A swipe sends it away. */
@Composable
fun Snacks() {
    val api = Editor.api
    var staged by remember { mutableStateOf(false) }
    val seen = remember { object { var count = api.changeCount } }
    LaunchedEffect(api.changeCount) {
        // (a write or Undo all brings the count down: no message then)
        staged = api.changeCount > seen.count
        seen.count = api.changeCount
        delay(4000)
        staged = false
    }
    // a message sent away is not shown again while it stands
    var gone by remember { mutableStateOf("") }
    LaunchedEffect(api.toast) { if (api.toast.isEmpty()) gone = "" }
    val now = when {
        api.toast.isNotEmpty() && api.toast != gone -> Message(api.toast, api.toastSub, api.toastAction, api.toastError, api::toastAct)
        staged && !api.reviewOpen && !api.writeOpen -> Message(tr("Added to Review"), "", tr("Undo"), false) {
            staged = false
            api.undoLast()
        }
        else -> null
    }
    BoxWithConstraints(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing).padding(12.dp), Alignment.BottomCenter) {
        // a phone's bar, and the Review button over it
        val home = api.loaded && !api.reviewOpen && !api.writeOpen && maxWidth < MediumFrom
        val chrome = LocalChrome.current
        val button = if (home && api.changeCount > 0) 72.dp else 0.dp
        Box(Modifier.offset { IntOffset(0, -((if (home) 64.dp * (1 - chrome.away) else 0.dp) + button).roundToPx()) }) {
            Snack(now) { if (api.toast.isNotEmpty()) gone = api.toast else staged = false }
        }
    }
}

/** The editor's message at the end of a sheet, whose window covers [Snacks]. */
@Composable
fun SheetSnack(modifier: Modifier) {
    val api = Editor.api
    var gone by remember { mutableStateOf("") }
    Box(modifier.fillMaxWidth().padding(horizontal = 12.dp), Alignment.Center) {
        Snack(if (api.toast.isEmpty() || api.toast == gone) null else Message(api.toast, api.toastSub, api.toastAction, api.toastError, api::toastAct)) { gone = api.toast }
    }
}

@Composable
private fun Snack(message: Message?, onDismiss: () -> Unit) {
    // (what leaves keeps its text)
    var last by remember { mutableStateOf<Message?>(null) }
    if (message != null) last = message
    val motion = MaterialTheme.motionScheme
    AnimatedVisibility(
        message != null,
        enter = slideInVertically(motion.defaultSpatialSpec()) { it } + fadeIn(motion.defaultEffectsSpec()),
        exit = slideOutVertically(motion.defaultSpatialSpec()) { it } + fadeOut(motion.fastEffectsSpec()),
    ) {
        val m = last ?: return@AnimatedVisibility
        key(m.text) {
            SwipeToDismissBox(rememberSwipeToDismissBoxState(), {}, Modifier.widthIn(max = 560.dp).padding(bottom = 12.dp), onDismiss = { onDismiss() }) {
                val colors = MaterialTheme.colorScheme
                Snackbar(
                    action = if (m.action.isEmpty()) null else ({
                        TextButton(m.act, ButtonDefaults.shapes(), colors = ButtonDefaults.textButtonColors(contentColor = if (m.error) colors.onErrorContainer else SnackbarDefaults.actionColor)) { Text(m.action) }
                    }),
                    shape = MaterialTheme.shapes.large,
                    containerColor = if (m.error) colors.errorContainer else SnackbarDefaults.color,
                    contentColor = if (m.error) colors.onErrorContainer else SnackbarDefaults.contentColor,
                ) {
                    Column {
                        Text(m.text)
                        if (m.sub.isNotEmpty()) Text(m.sub, style = MaterialTheme.typography.bodySmall)
                    }
                }
            }
        }
    }
}
