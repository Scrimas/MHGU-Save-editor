package io.github.scrimas.mhgusaveeditor.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.LoadingIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.ChangeRow
import io.github.scrimas.mhgusaveeditor.bridge.Confidence
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.num
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.bridge.trn
import kotlinx.coroutines.launch

/** The staged changes: each opens its field, and is undone by its button or by swiping it away. */
@Composable
fun ReviewSheet() {
    val api = Editor.api
    Sheet(api.reviewOpen, { api.reviewOpen = false }, title = tr("Review"), sub = api.reviewSummary, foot = { if (api.changes.isNotEmpty()) ReviewFoot() }) {
        if (api.changes.isEmpty()) {
            Empty(tr("Nothing staged yet. Every edit appears here with the value it replaces, and you can undo each one."), icon = R.drawable.ic_review)
            return@Sheet
        }
        LazyColumn(Modifier.weight(1f, false), contentPadding = PaddingValues(Gutter, 0.dp, Gutter, 12.dp)) {
            val rows = api.changes
            items(rows.size, { rows[it].id }) { i ->
                val c = rows[i]
                // its place in its group
                val from = (i downTo 0).first { rows[it].first }
                val to = (i + 1..rows.lastIndex).firstOrNull { rows[it].first } ?: rows.size
                Column(Modifier.animateItem().padding(bottom = ListItemDefaults.SegmentedGap)) {
                    if (c.first) Heading(c.group)
                    Change(c, i - from, to - from)
                }
            }
        }
    }
}

@Composable
private fun ReviewFoot() {
    val api = Editor.api
    Column(Modifier.padding(24.dp, 12.dp), Arrangement.spacedBy(12.dp)) {
        if (api.derivedCount > 0) Caution(Confidence.Derived, tr("Derived: worked out from the game's code, not yet checked in game. Untagged changes are confirmed in game."))
        Impossible()
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(api::undoAll, ButtonDefaults.shapes(), Modifier.weight(1f)) { Text(tr("Undo all")) }
            Button(
                {
                    api.checkEmulator()
                    api.reviewOpen = false
                    api.writeOpen = true
                },
                ButtonDefaults.shapes(), Modifier.weight(1f),
            ) {
                Glyph(R.drawable.ic_write, modifier = Modifier.padding(end = 8.dp).size(20.dp))
                Text(tr("Write…"))
            }
        }
    }
}

@Composable
private fun Change(c: ChangeRow, index: Int, count: Int) {
    val api = Editor.api
    val haptic = LocalHapticFeedback.current
    val state = rememberSwipeToDismissBoxState()
    LaunchedEffect(state.targetValue) { if (state.targetValue != SwipeToDismissBoxValue.Settled) haptic.performHapticFeedback(HapticFeedbackType.GestureThresholdActivate) }
    SwipeToDismissBox(
        state,
        backgroundContent = {
            Surface(Modifier.fillMaxSize(), ListItemDefaults.segmentedShapes(index, count).shape, MaterialTheme.colorScheme.errorContainer) {
                val right = state.dismissDirection == SwipeToDismissBoxValue.StartToEnd
                Box(Modifier.padding(horizontal = 24.dp), if (right) Alignment.CenterStart else Alignment.CenterEnd) { Glyph(R.drawable.ic_undo) }
            }
        },
        onDismiss = { api.undoSwiped(c.id) },
    ) {
        Surface(
            {
                api.reviewOpen = false
                api.goto(c.key)
            },
            shape = ListItemDefaults.segmentedShapes(index, count).shape, color = MaterialTheme.colorScheme.surfaceBright,
        ) {
            Row(Modifier.padding(start = 16.dp, top = 12.dp, bottom = 12.dp, end = 4.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
                Column(Modifier.weight(1f), Arrangement.spacedBy(2.dp)) {
                    Text(c.title, style = MaterialTheme.typography.bodyLargeEmphasized)
                    Note(c.sub)
                    if (c.confidence != Confidence.Confirmed) ConfidenceLabel(c.confidence)
                    if (c.single) FromTo("", c.old, c.new, c.warning.isNotEmpty())
                    c.lines.forEach { FromTo(it.label, it.old, it.new, it.warning.isNotEmpty()) }
                    if (c.more > 0) Note(tr("and {} more", num(c.more)))
                    Note(c.note)
                    Warning(c.warning)
                }
                GlyphButton(R.drawable.ic_undo, tr("Undo {}", c.title)) { api.undo(c.id) }
            }
        }
    }
}

/** A value, what it was and what it becomes; under its label when they don't fit beside it. */
@Composable
fun FromTo(label: String, old: String, new: String, bad: Boolean = false) {
    val colors = MaterialTheme.colorScheme
    val style = MaterialTheme.typography.bodyMedium
    FlowRow(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
        if (label.isNotEmpty()) Text(label, Modifier.weight(1f), style = style)
        Text(old, color = colors.onSurfaceVariant, style = style)
        Text("→", color = colors.onSurfaceVariant, style = style)
        Text(new, color = if (bad) colors.error else colors.onSurface, style = style, fontWeight = FontWeight.Medium)
    }
}

@Composable
private fun Caution(level: Confidence, text: String) = Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
    Box(Modifier.padding(top = 6.dp).size(8.dp).clip(CircleShape)) { Surface(Modifier.fillMaxSize(), color = ownColors.of(level)) {} }
    Note(text)
}

/** That values the game cannot produce are about to be written, and why that matters. */
@Composable
private fun Impossible() {
    val api = Editor.api
    if (api.warnCount > 0) Warning(trn("{n} value the game cannot produce is written as it is.", "{n} values the game cannot produce are written as they are.", api.warnCount) + " " + api.warnWhy)
}

/** Write: what changes, the game closed, a snapshot first, the files. The one step that changes them. */
@Composable
fun WriteScreen() {
    val api = Editor.api
    // Android can't see other apps: the game being closed is confirmed here
    var closed by remember(api.writeOpen) { mutableStateOf(false) }
    var snapshot by remember(api.writeOpen) { mutableStateOf(api.settings.snapshotFirst) }
    var paths by remember { mutableStateOf(false) }
    var writing by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val haptic = LocalHapticFeedback.current
    FullScreen(
        api.writeOpen, { api.writeOpen = false }, title = api.writeTitle, sub = api.writeSub,
        bottom = {
            Box(Modifier.fillMaxWidth().navigationBarsPadding().padding(16.dp), Alignment.Center) {
                Button(
                    {
                        writing = true
                        scope.launch {
                            val done = api.write(snapshot)
                            writing = false
                            haptic.performHapticFeedback(if (done) HapticFeedbackType.Confirm else HapticFeedbackType.Reject)
                            if (done) api.writeOpen = false
                        }
                    },
                    ButtonDefaults.shapesFor(ButtonDefaults.MediumContainerHeight),
                    Modifier.widthIn(max = 608.dp).fillMaxWidth(),
                    enabled = closed && !writing,
                    contentPadding = ButtonDefaults.contentPaddingFor(ButtonDefaults.MediumContainerHeight),
                ) {
                    if (writing) LoadingIndicator(Modifier.padding(end = 8.dp).size(24.dp), MaterialTheme.colorScheme.onPrimary) else Glyph(R.drawable.ic_write, modifier = Modifier.padding(end = 8.dp).size(24.dp))
                    Text(if (snapshot) tr("Snapshot and write") else tr("Write without snapshot"), style = MaterialTheme.typography.titleMediumEmphasized)
                }
            }
        },
    ) { pad ->
        Column(Modifier.verticalScroll(rememberScrollState()).padding(pad).padding(horizontal = Gutter).widthIn(max = 640.dp)) {
            Heading(tr("What changes")) {
                TextButton({
                    api.writeOpen = false
                    api.reviewOpen = true
                }) { Text(tr("Back to Review")) }
            }
            val rows = api.writeRows
            Entries(rows.size) { i ->
                val r = rows[i]
                Block(index = i, count = rows.size) {
                    if (r.old.isNotEmpty() || r.new.isNotEmpty()) FromTo(r.title, r.old, r.new, r.warning.isNotEmpty()) else {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text(r.title, Modifier.weight(1f), style = MaterialTheme.typography.bodyMedium)
                            Note(r.right)
                        }
                    }
                    if (r.confidence != Confidence.Confirmed) ConfidenceLabel(r.confidence)
                    Warning(r.warning)
                }
            }
            Heading(tr("Before writing"))
            CheckEntry(
                tr("MHGU Recomp is closed"), closed, index = 0, count = 2,
                sub = tr("Use Exit game in its menu first: it overwrites the save when it exits. Android doesn't let the editor check this itself."),
            ) { closed = it }
            CheckEntry(
                tr("Take a snapshot first (recommended)"), snapshot, Modifier.padding(top = ListItemDefaults.SegmentedGap), 1, 2,
                tr("You can restore it any time from Snapshots in More."),
            ) { snapshot = it }
            if (api.derivedCount + api.warnCount > 0) Column(Modifier.padding(8.dp, 16.dp, 8.dp, 0.dp), Arrangement.spacedBy(8.dp)) {
                if (api.derivedCount > 0) Caution(
                    Confidence.Derived,
                    if (snapshot) {
                        trn("{n} change is Derived: worked out from the game's code, not yet checked in game. Keep the snapshot on.", "{n} changes are Derived: worked out from the game's code, not yet checked in game. Keep the snapshot on.", api.derivedCount)
                    } else {
                        trn("{n} change is Derived: worked out from the game's code, not yet checked in game. A snapshot lets you go back.", "{n} changes are Derived: worked out from the game's code, not yet checked in game. A snapshot lets you go back.", api.derivedCount)
                    },
                )
                Impossible()
            }
            Heading(tr("Files")) { TextButton({ paths = !paths }) { Text(if (paths) tr("Hide paths") else tr("Show paths")) } }
            val files = api.writeTargets
            Block {
                Text(if (files.size == 1) tr("The data goes into the save file.") else trn("The same data goes into all {n} save file.", "The same data goes into all {n} save files.", files.size), style = MaterialTheme.typography.bodyMedium)
                if (paths) {
                    Note(api.sourceLabel)
                    files.forEach { Text(it, color = MaterialTheme.colorScheme.onSurfaceVariant, fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.bodySmall) }
                }
            }
        }
    }
}

/** Opens what the bulk action or goal [id] would change, to add it to Review. */
fun preview(id: String) = over {
    val api = Editor.api
    // (nothing to preview: the editor says so itself)
    var found by remember { mutableStateOf<Boolean?>(null) }
    LaunchedEffect(Unit) {
        found = api.openPreview(id)
        if (found == false) close()
    }
    val p = api.preview
    if (found == null) return@over
    Sheet(p.title, p.summary) {
        Column(Modifier.weight(1f, false).verticalScroll(rememberScrollState()).padding(horizontal = Gutter), Arrangement.spacedBy(12.dp)) {
            if (p.confidence != Confidence.Confirmed) Box(Modifier.padding(horizontal = 8.dp)) { ConfidenceLabel(p.confidence) }
            if (!p.empty) Entries(p.lines.size + if (p.more > 0) 1 else 0) { i ->
                Block(index = i, count = p.lines.size + if (p.more > 0) 1 else 0) {
                    p.lines.getOrNull(i)?.let { FromTo(it.label, it.old, it.new) } ?: Note(tr("and {} more", num(p.more)))
                }
            }
            Note(p.note, Modifier.padding(horizontal = 8.dp))
        }
        Row(Modifier.fillMaxWidth().padding(24.dp, 12.dp, 24.dp, 24.dp), Arrangement.spacedBy(8.dp, Alignment.End)) {
            TextButton(::close, ButtonDefaults.shapes()) { Text(if (p.empty) tr("Close") else tr("Cancel")) }
            if (!p.empty) Button({
                api.applyPreview(p.id)
                close()
            }, ButtonDefaults.shapes()) { Text(p.action) }
        }
    }
}
