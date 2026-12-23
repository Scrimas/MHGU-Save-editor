package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.MonsterRow
import io.github.scrimas.mhgusaveeditor.bridge.num
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.CheckEntry
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.GameIcon
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.NumberEntry
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.entries
import io.github.scrimas.mhgusaveeditor.ui.preview

/** The crowns of the Guild Card's monster list, readable on light and dark. */
private val Gold = Color(0xFFC08A00)
private val Silver = Color(0xFF858C96)

/** Every monster's hunts, captures, sizes and Hunter's Notes page. */
@Composable
fun MonstersPage(pad: PaddingValues) {
    val api = Editor.api
    val rows = api.monsters
    SheetList(rows, { it.index }, { it.name }, { it.sub }, pad, { MonsterRecord(it) }) { open, onOpen ->
        val state = rememberLazyListState()
        ShowJump({ api.jumpRow }) { state.show(it + 1) }
        LazyColumn(state = state, contentPadding = pad) {
            item("head", "head") {
                ListHead(Page.Monsters, api.monsterFilter, tr("Search monsters"), {
                    api.monsterFilter = it
                    api.filterMonsters()
                }) {
                    Chip(tr("Large only"), api.monsterLargeOnly) {
                        api.monsterLargeOnly = !api.monsterLargeOnly
                        api.filterMonsters()
                    }
                    Chip(tr("Missing a crown"), api.monsterMissing) {
                        api.monsterMissing = !api.monsterMissing
                        api.filterMonsters()
                    }
                    ActionChip(tr("Max hunts…"), R.drawable.ic_max) { preview("monsters:hunts") }
                    ActionChip(tr("Every crown…"), R.drawable.ic_crown) { preview("crowns") }
                }
            }
            if (rows.isEmpty()) item("empty", "empty") { Empty(if (api.monsterMissing) tr("Every monster shown has its crowns.") else tr("No monster matches the search.")) }
            entries(rows, { it.index }) { i, m ->
                Entry(
                    m.name, index = i, count = rows.size,
                    sub = tr("Hunted") + " " + num(m.hunts) + " · " + tr("Captured") + " " + num(m.captures) + if (m.hasSize) " · ${m.min}–${m.max}\u00a0%" else "",
                    warning = m.warning, key = "mon:${m.index}", changed = m.changed, selected = m.index == open,
                    leading = { GameIcon(m.icon) },
                    trailing = if (m.mini || m.crown > 0) ({ Crowns(m) }) else null,
                ) { onOpen(m.index) }
            }
        }
    }
}

/** The mini crown, small, and the one for the largest size. */
@Composable
private fun Crowns(m: MonsterRow) = Row(verticalAlignment = Alignment.Bottom) {
    if (m.mini) Glyph(R.drawable.ic_crown, tr("Mini"), Modifier.size(18.dp), Gold)
    if (m.crown > 0) Glyph(R.drawable.ic_crown, if (m.crown == 2) tr("Gold") else tr("Silver"), Modifier.size(28.dp), if (m.crown == 2) Gold else Silver)
}

@Composable
private fun MonsterRecord(m: MonsterRow) {
    val api = Editor.api
    val key = "mon:${m.index}:"
    val gap = Modifier.padding(horizontal = 8.dp)
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Warning(m.warning, gap)
        Entries(2) { i ->
            if (i == 0) NumberEntry(tr("Hunted"), m.hunts, 9999, index = 0, count = 2, was = m.wasHunts, key = key + "hunts") { api.setMonster(m.index, "hunts", it) }
            else NumberEntry(tr("Captured"), m.captures, 9999, index = 1, count = 2, was = m.wasCaptures, key = key + "captures") { api.setMonster(m.index, "captures", it) }
        }
        Note(tr("Hunted counts kills only; the game's monster list shows hunted plus captured. Every edit also rebuilds the Guild Card's monster log."), gap)
        if (m.hasSize) {
            Entries(2) { i ->
                if (i == 0) {
                    NumberEntry(tr("Smallest") + (if (m.mini) " · " + tr("Mini") else "") + " (%)", m.min, 200, index = 0, count = 2, limit = 0, was = m.wasMin, key = key + "min") { api.setMonster(m.index, "min", it) }
                } else {
                    val crown = if (m.crown == 2) " · " + tr("Gold") else if (m.crown == 1) " · " + tr("Silver") else ""
                    NumberEntry(tr("Largest") + crown + " (%)", m.max, 200, index = 1, count = 2, limit = 0, was = m.wasMax, key = key + "max") { api.setMonster(m.index, "max", it) }
                }
            }
            Note(m.thresholds, gap)
        } else {
            Note(tr("No size record"), gap)
        }
        if (m.hasNotes) CheckEntry(tr("Hunter's Notes page of {}", m.name), m.notes, was = m.wasNotes, key = key + "notes") { api.setMonster(m.index, "notes", if (it) 1 else 0) }
    }
}
