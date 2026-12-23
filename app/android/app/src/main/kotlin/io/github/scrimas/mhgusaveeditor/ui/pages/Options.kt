package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.OptionRow
import io.github.scrimas.mhgusaveeditor.bridge.PhraseRow
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ChangedDot
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.Chips
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.NumberEntry
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.PageNote
import io.github.scrimas.mhgusaveeditor.ui.Segments
import io.github.scrimas.mhgusaveeditor.ui.TextEntry
import io.github.scrimas.mhgusaveeditor.ui.Was

/** A tab of Options: the game's options (0), the chat's shoutouts (1), the title menu's settings (2). */
@Composable
fun OptionsPage(tab: Int, api: Api, pad: PaddingValues) {
    Box(Modifier.fillMaxSize(), Alignment.TopCenter) {
        // (the shoutouts are built whatever the tab: the editor's, not the tab's)
        if (tab == 1) Shoutouts(pad) else OptionList(api.optionRows, pad)
    }
}

private val formWidth = Modifier.widthIn(max = 672.dp).fillMaxSize()

/** Each row's place in its group, as (index, count): a row with a heading starts one. */
private fun places(heads: List<String>): List<Pair<Int, Int>> {
    val starts = heads.indices.filter { it == 0 || heads[it].isNotEmpty() }
    return starts.flatMapIndexed { group, from ->
        val count = starts.getOrElse(group + 1) { heads.size } - from
        List(count) { it to count }
    }
}

@Composable
private fun OptionList(rows: List<OptionRow>, pad: PaddingValues) {
    val state = rememberLazyListState()
    // Review opened the page at an option
    LaunchedEffect(Editor.api.jumpSeq) {
        val i = rows.indexOfFirst { it.id == Editor.api.highlight }
        if (i >= 0) state.animateScrollToItem(i)
    }
    val places = remember(rows) { places(rows.map { it.head }) }
    LazyColumn(formWidth, state, contentPadding = pad) {
        items(rows.size, { rows[it].id }) { i ->
            Column(Modifier.padding(horizontal = Gutter).padding(bottom = ListItemDefaults.SegmentedGap)) {
                if (i == 0) Note(Page.Options.note, Modifier.padding(horizontal = 4.dp))
                if (rows[i].head.isNotEmpty()) Heading(rows[i].head)
                Option(rows[i], places[i].first, places[i].second)
            }
        }
    }
}

/** A number, two or three choices side by side, or a list of them that opens. */
@Composable
private fun Option(r: OptionRow, index: Int, count: Int) {
    fun set(v: Int) = Editor.api.setOption(r.id, v)
    when {
        r.number -> NumberEntry(r.name, r.value, r.max, index = index, count = count, was = r.was, key = r.id, onChange = ::set)
        r.choices.size <= 3 -> Block(index = index, count = count, key = r.id) { Choices(r.name, r.choices, r.value, r.was, r.id, ::set) }
        else -> ChoiceEntry(r.name, r.choices, r.value, index = index, count = count, was = r.was, key = r.id, onPick = ::set)
    }
}

@Composable
private fun Choices(name: String, choices: List<String>, value: Int, was: String, key: String, onPick: (Int) -> Unit) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(name, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
        if (was.isNotEmpty()) ChangedDot()
    }
    Segments(choices, value, onPick = onPick)
    Was(was, key)
}

/** A phrase's key, as Review names it. */
private fun key(r: PhraseRow, group: Int) = "chat:${if (r.auto) "auto" else "phrase"}:$group:${r.index}"

/** The chat group in use, then the phrases of the group shown: the shoutouts and the auto-shoutouts. */
@Composable
private fun Shoutouts(pad: PaddingValues) {
    val api = Editor.api
    val rows = api.phrases
    val group = api.chatShown
    val state = rememberLazyListState()
    // Review opened the page at a phrase (two items come before them)
    LaunchedEffect(api.jumpSeq) {
        val i = rows.indexOfFirst { key(it, group) == api.highlight || it.auto && api.highlight == "auto-on" }
        if (i >= 0) state.animateScrollToItem(i + 2)
        else if (api.highlight == "chat-group") state.animateScrollToItem(0)
    }
    val places = remember(rows) { places(rows.map { it.head }) }
    LazyColumn(formWidth, state, contentPadding = pad) {
        item {
            PageNote(Page.Options)
            Block(Modifier.padding(Gutter, 12.dp, Gutter, 0.dp), key = "chat-group") {
                Choices(tr("Group in use"), api.chatGroups, api.chatGroup, api.wasChatGroup, "chat-group", api::setChatGroup)
            }
        }
        item {
            Column(Modifier.padding(top = 12.dp)) {
                Note(tr("Showing"), Modifier.padding(horizontal = Gutter + 16.dp))
                Chips { api.chatGroups.forEachIndexed { i, name -> Chip(name, i == group) { api.showChatGroup(i) } } }
            }
        }
        // (the group in the key: a field's text is its own group's)
        items(rows.size, { key(rows[it], group) }) { i ->
            val r = rows[i]
            Column(Modifier.padding(horizontal = Gutter).padding(bottom = ListItemDefaults.SegmentedGap)) {
                if (r.head.isNotEmpty()) Heading(r.head) { if (r.auto) Was(api.wasAutoOn, "auto-on") }
                Phrase(r, places[i].first, places[i].second, key(r, group))
            }
        }
    }
}

@Composable
private fun Phrase(r: PhraseRow, index: Int, count: Int, key: String) = Block(index = index, count = count, key = key) {
    TextEntry(r.label, r.text) { Editor.api.setPhrase(r.auto, r.index, it) }
    if (r.auto) {
        Row(Modifier.fillMaxWidth().heightIn(min = 48.dp).toggleable(r.on, role = Role.Switch) { Editor.api.setAutoOn(r.index, it) }, verticalAlignment = Alignment.CenterVertically) {
            Text(tr("On"), Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
            Switch(r.on, null)
        }
    }
    Was(r.was, key)
}
