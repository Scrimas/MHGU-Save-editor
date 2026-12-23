package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.RequestRow
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.CheckEntry
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.SearchField
import io.github.scrimas.mhgusaveeditor.ui.Segments
import io.github.scrimas.mhgusaveeditor.ui.ShapeIcon
import io.github.scrimas.mhgusaveeditor.ui.Was
import io.github.scrimas.mhgusaveeditor.ui.entries

/** The villagers' requests: which are accepted, which were reported back. */
@Composable
fun RequestsPage(pad: PaddingValues) {
    val api = Editor.api
    val rows = api.requests
    val filters = listOf("open", "done", "all")
    SheetList(rows, { it.index }, { it.name }, { it.sub }, pad, { RequestMarks(it) }) { open, onOpen ->
        val state = rememberLazyListState()
        ShowJump({ api.jumpRow }) { state.show(it + 1) }
        LazyColumn(state = state, contentPadding = pad) {
            item("head", "head") {
                Column(Modifier.padding(horizontal = Gutter).padding(bottom = 12.dp), Arrangement.spacedBy(12.dp)) {
                    SearchField(api.requestSearch, tr("Search requests or villages")) {
                        api.requestSearch = it
                        api.filterRequests()
                    }
                    Segments(listOf(tr("Open"), tr("Reported"), tr("All")), filters.indexOf(api.requestFilter)) {
                        api.requestFilter = filters[it]
                        api.filterRequests()
                    }
                    // what Reported costs, said before anything is ticked
                    Surface(shape = MaterialTheme.shapes.largeIncreased, color = MaterialTheme.colorScheme.tertiaryContainer) {
                        Row(Modifier.padding(16.dp), Arrangement.spacedBy(12.dp)) {
                            Glyph(R.drawable.ic_warning)
                            Text(tr("Reported skips the talk with the villager, so the game never hands over that reward. Leave it unticked and report in game to get the reward."), style = MaterialTheme.typography.bodyMedium)
                        }
                    }
                }
            }
            if (rows.isEmpty()) item("empty", "empty") {
                Empty(
                    when {
                        api.requestSearch.isNotEmpty() -> tr("No request matches the search.")
                        api.requestFilter == "open" -> tr("Every request is reported.")
                        api.requestFilter == "done" -> tr("No request is reported yet.")
                        else -> tr("No requests.")
                    },
                )
            }
            entries(rows, { it.index }) { i, r ->
                Entry(
                    r.name, index = i, count = rows.size, sub = r.sub, overline = if (r.completed) tr("Reported") else if (r.accepted) tr("Accepted") else "",
                    was = r.was, key = "request:${r.index}", changed = r.changed, selected = r.index == open, leading = { Progress(r) },
                ) { onOpen(r.index) }
            }
        }
    }
}

/** How far a request is: waiting, accepted, reported. */
@Composable
private fun Progress(r: RequestRow) {
    val colors = MaterialTheme.colorScheme
    when {
        r.completed -> ShapeIcon(R.drawable.ic_check, container = colors.primaryContainer, content = colors.onPrimaryContainer)
        r.accepted -> ShapeIcon(R.drawable.ic_quests)
        else -> ShapeIcon(R.drawable.ic_request, CircleShape, colors.surfaceContainerHigh, colors.onSurfaceVariant)
    }
}

@Composable
private fun RequestMarks(r: RequestRow) {
    val api = Editor.api
    if (!r.hasFlags) return Note(tr("No requests."), Modifier.padding(horizontal = 8.dp))
    Entries(2) { i ->
        if (i == 0) {
            CheckEntry(tr("Accepted"), r.accepted, index = 0, count = 2, sub = tr("Accepted posts the request's quest on the board, as talking to the villager does.")) { api.setRequest(r.index, "accepted", it) }
        } else {
            CheckEntry(
                tr("Reported"), r.completed, index = 1, count = 2,
                sub = tr("Reported: the cleared quest was reported back to the villager. Unticked, the game asks you to report it. The game hands out the reward only when you report yourself, so ticking it here loses that reward."),
            ) { api.setRequest(r.index, "completed", it) }
        }
    }
    Column(Modifier.padding(8.dp, 12.dp)) { Was(r.was, "request:${r.index}") }
}
