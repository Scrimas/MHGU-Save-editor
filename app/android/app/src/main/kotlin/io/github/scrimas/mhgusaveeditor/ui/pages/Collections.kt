package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.ButtonGroupDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ToggleButton
import androidx.compose.material3.ToggleButtonDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.ArtRow
import io.github.scrimas.mhgusaveeditor.bridge.DeviantRow
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ChangedDot
import io.github.scrimas.mhgusaveeditor.ui.CheckEntry
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.GameIcon
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.NumberEntry
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.entries
import io.github.scrimas.mhgusaveeditor.ui.ownColors
import io.github.scrimas.mhgusaveeditor.ui.preview

/** Hunter Arts, the Canteen's dishes and ingredients, awards, and the deviants' Special Permits. */
@Composable
fun CollectionsPage(tab: Int, api: Api, pad: PaddingValues) {
    // (the arts and the deviants are there whatever the tab)
    when (tab) {
        0 -> Arts(pad)
        4 -> Deviants(pad)
        else -> Checklist(tab, api, pad)
    }
}

@Composable
private fun Head(deviants: Boolean = false) {
    val api = Editor.api
    ListHead(Page.Collections, api.checkSearch, tr("Search"), {
        api.checkSearch = it
        api.filterChecks()
    }) {
        Chip(tr("Missing only"), api.checkMissing) {
            api.checkMissing = !api.checkMissing
            api.filterChecks()
        }
        if (deviants) {
            ActionChip(tr("All levels…"), R.drawable.ic_max) { preview("deviants:levels") }
            ActionChip(tr("Max permits…"), R.drawable.ic_max) { preview("deviants:permits") }
        } else {
            ActionChip(tr("Check all…"), R.drawable.ic_check) { preview("checks:all") }
            ActionChip(tr("Uncheck all…"), R.drawable.ic_close) { preview("checks:none") }
        }
    }
}

@Composable
private fun Checklist(tab: Int, api: Api, pad: PaddingValues) {
    val empty = if (Editor.api.checkMissing) tr("Nothing is missing here.") else tr("Nothing matches the search.")
    EntryGrid(api.checks, { it.key }, pad, empty, { if (api === Editor.api) api.jumpRow else -1 }, { Head() }) { index, count, c ->
        CheckEntry(
            c.name, c.on, index = index, count = count, key = "check:$tab:${c.key}", changed = c.changed,
            leading = if (c.hasIcon) ({ GameIcon(c.icon, Modifier.alpha(if (c.on) 1f else 0.45f), 40.dp) }) else null,
        ) { api.setCheck(c.key, it) }
    }
}

@Composable
private fun Arts(pad: PaddingValues) {
    val api = Editor.api
    val rows = api.arts
    // the art and level Review opened the page at
    fun lit(a: ArtRow) = a.ids.any { "check:0:$it" == api.highlight }
    EntryGrid(
        rows, { it.ids.first() }, pad, if (api.checkMissing) tr("Every Hunter Art is unlocked.") else tr("No art matches the search."),
        { if (api.collectionTab == 0) rows.indexOfFirst(::lit) else -1 }, { Head() },
    ) { index, count, a ->
        Block(index = index, count = count, key = if (lit(a)) api.highlight else "", padding = PaddingValues(16.dp, 6.dp, 12.dp, 6.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(a.name, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
                if (a.changed) ChangedDot()
                Levels(a)
            }
        }
    }
}

/** An art's levels as connected buttons, each on or off by itself. */
@Composable
private fun Levels(a: ArtRow) = Row(horizontalArrangement = Arrangement.spacedBy(ButtonGroupDefaults.ConnectedSpaceBetween)) {
    a.ids.forEachIndexed { i, id ->
        val name = listOf("I", "II", "III")[i]
        ToggleButton(
            a.on[i],
            { Editor.api.setCheck(id, it) },
            Modifier.size(48.dp).semantics {
                role = Role.Checkbox
                contentDescription = if (a.ids.size == 1) a.name else a.name + " " + name
            },
            shapes = when {
                a.ids.size == 1 -> ToggleButtonDefaults.shapesFor(ToggleButtonDefaults.size)
                i == 0 -> ButtonGroupDefaults.connectedLeadingButtonShapes()
                i == a.ids.lastIndex -> ButtonGroupDefaults.connectedTrailingButtonShapes()
                else -> ButtonGroupDefaults.connectedMiddleButtonShapes()
            },
            contentPadding = PaddingValues(),
        ) { if (a.ids.size == 1) Glyph(R.drawable.ic_check, modifier = Modifier.size(20.dp)) else Text(name) }
    }
}

@Composable
private fun Deviants(pad: PaddingValues) {
    val api = Editor.api
    val rows = api.deviants
    // (Review opens the page at one of a deviant's numbers: "permits:3", "levels:3")
    fun lit(d: DeviantRow) = api.collectionTab == 4 && api.highlight.substringAfterLast(':') == "${d.index}"
    SheetList(rows, { it.index }, { it.name }, { it.gate }, pad, { DeviantNumbers(it) }) { open, onOpen ->
        val state = rememberLazyListState()
        ShowJump({ rows.indexOfFirst(::lit) }) { state.show(it + 1) }
        LazyColumn(state = state, contentPadding = pad) {
            item("head", "head") { Head(true) }
            if (rows.isEmpty()) item("empty", "empty") { Empty(if (api.checkMissing) tr("Every deviant has every level cleared.") else tr("No deviant matches the search.")) }
            entries(rows, { it.index }) { i, d ->
                Entry(
                    d.name, index = i, count = rows.size,
                    sub = tr("Special Permits") + " " + d.permits + " · " + tr("Levels cleared") + " " + d.levels + " / " + d.total,
                    warning = d.gate, key = if (lit(d)) api.highlight else "",
                    changed = d.wasPermits.isNotEmpty() || d.wasLevels.isNotEmpty() || d.wasPoints.isNotEmpty() || d.wasWaiting.isNotEmpty(),
                    selected = d.index == open,
                    leading = { GameIcon(d.icon) },
                    trailing = { LevelRing(d) },
                ) { onOpen(d.index) }
            }
        }
    }
}

/** How many of a deviant's levels are cleared; a check once all are. */
@Composable
private fun LevelRing(d: DeviantRow) {
    val colors = MaterialTheme.colorScheme
    if (d.levels == d.total) return Glyph(R.drawable.ic_check, tint = ownColors.confirmed)
    CircularProgressIndicator({ d.levels / d.total.toFloat() }, Modifier.size(24.dp), colors.primary, 4.dp, colors.secondaryContainer)
}

@Composable
private fun DeviantNumbers(d: DeviantRow) {
    val n = d.index
    fun set(what: String): (Int) -> Unit = { Editor.api.setDeviant(n, what, it) }
    Entries(4) { i ->
        when (i) {
            0 -> NumberEntry(tr("Special Permits"), d.permits, 99, index = 0, count = 4, was = d.wasPermits, key = "permits:$n", onChange = set("permits"))
            1 -> NumberEntry(tr("Special Permit points of {}", d.name), d.points, 9999, index = 1, count = 4, was = d.wasPoints, key = "permit-points:$n", onChange = set("points"))
            2 -> NumberEntry(tr("Points of {} waiting at the Courier", d.name), d.waiting, 9999, index = 2, count = 4, was = d.wasWaiting, key = "permit-wait:$n", onChange = set("waiting"))
            else -> NumberEntry(tr("Levels cleared"), d.levels, d.total, index = 3, count = 4, was = d.wasLevels, key = "levels:$n", onChange = set("levels"))
        }
    }
}
