package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.staggeredgrid.LazyVerticalStaggeredGrid
import androidx.compose.foundation.lazy.staggeredgrid.StaggeredGridCells
import androidx.compose.foundation.lazy.staggeredgrid.StaggeredGridItemSpan
import androidx.compose.foundation.lazy.staggeredgrid.items
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.LinearWavyProgressIndicator
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Confidence
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.Goal
import io.github.scrimas.mhgusaveeditor.bridge.StatCard
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ConfidenceLabel
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.ProgressEntry
import io.github.scrimas.mhgusaveeditor.ui.ShapeIcon
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.go
import io.github.scrimas.mhgusaveeditor.ui.ownColors
import io.github.scrimas.mhgusaveeditor.ui.preview

/** Home: Hunter Rank and Zenny, how far the save is (each row opens its page), the quick goals. */
@Composable
fun OverviewPage(pad: PaddingValues) {
    val api = Editor.api
    var allDone by rememberSaveable { mutableStateOf(false) }
    // the last two are values, not progress (views/overview.rs)
    val values = api.stats.takeLast(2)
    val progress = api.stats.dropLast(2)
    LazyVerticalStaggeredGrid(
        StaggeredGridCells.Adaptive(300.dp),
        contentPadding = PaddingValues(Gutter, pad.calculateTopPadding(), Gutter, pad.calculateBottomPadding()),
        verticalItemSpacing = 12.dp,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        // (the copies of the save differ, a file of the Definitive Edition is missing…)
        if (api.warning.isNotEmpty()) item(span = StaggeredGridItemSpan.FullLine) { Block { Warning(api.warning) } }
        item(span = StaggeredGridItemSpan.FullLine) {
            Row(Modifier.height(IntrinsicSize.Max), Arrangement.spacedBy(12.dp)) {
                values.forEachIndexed { i, s -> Value(s, i == 0, Modifier.weight(1f).fillMaxHeight()) }
            }
        }
        item(span = StaggeredGridItemSpan.FullLine) {
            Entries(progress.size) { i -> Progress(progress[i], i, progress.size) }
        }
        item(span = StaggeredGridItemSpan.FullLine) {
            Column(Modifier.padding(8.dp, 16.dp, 8.dp, 4.dp), Arrangement.spacedBy(4.dp)) {
                Text(tr("Quick goals"), style = MaterialTheme.typography.headlineSmallEmphasized)
                Note(tr("Each goal adds its changes to Review. Nothing is written until you press Write."))
                if (api.goals.isEmpty()) Note(tr("Every goal is already in this save."))
            }
        }
        items(api.goals, { it.id }) { GoalCard(it, Modifier.animateItem()) }
        val done = api.goalsDone
        if (done.isNotEmpty()) item(span = StaggeredGridItemSpan.FullLine) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(tr("Already in your save"), Modifier.padding(8.dp, 12.dp, 8.dp, 0.dp), style = MaterialTheme.typography.titleMediumEmphasized)
                val shown = if (allDone) done else done.take(3)
                Entries(shown.size) { i -> Entry(shown[i].title, index = i, count = shown.size, leading = { Glyph(R.drawable.ic_check, tint = ownColors.confirmed) }) }
                if (done.size > 3) TextButton({ allDone = !allDone }, ButtonDefaults.shapes()) { Text(if (allDone) tr("Show less") else tr("Show all {}", done.size)) }
            }
        }
    }
}

@Composable
private fun Value(s: StatCard, first: Boolean, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    Surface({ go(Page.of(s.page), s.tab) }, modifier, shape = MaterialTheme.shapes.extraLarge, color = if (first) colors.primaryContainer else colors.tertiaryContainer) {
        Column(Modifier.padding(20.dp)) {
            Text(s.title, style = MaterialTheme.typography.labelLarge)
            Text(s.value, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.headlineMediumEmphasized)
            Text(listOf(if (s.max) tr("Max") else "", s.sub).filter { it.isNotEmpty() }.joinToString(" · "), style = MaterialTheme.typography.bodySmall)
        }
    }
}

@Composable
private fun Progress(s: StatCard, index: Int, count: Int) {
    val p by animateFloatAsState(s.progress, MaterialTheme.motionScheme.slowSpatialSpec(), label = "progress")
    val page = Page.of(s.page)
    val color = if (s.done) ownColors.confirmed else MaterialTheme.colorScheme.primary
    ProgressEntry(s.title, s.value, index, count, { ShapeIcon(page.icon) }, { go(page, s.tab) }) {
        LinearWavyProgressIndicator({ p.coerceIn(0f, 1f) }, Modifier.fillMaxWidth(), color, amplitude = { if (it <= 0f || it >= 1f) 0f else 1f })
    }
}

@Composable
private fun GoalCard(g: Goal, modifier: Modifier) {
    val api = Editor.api
    val staged = g.state == 1
    Surface(modifier.fillMaxWidth(), MaterialTheme.shapes.extraLarge, if (staged) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceBright) {
        Column(Modifier.padding(20.dp), Arrangement.spacedBy(8.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(g.title, Modifier.weight(1f), style = MaterialTheme.typography.titleMediumEmphasized)
                if (staged) ShapeIcon(R.drawable.ic_check, MaterialShapes.Sunny.toShape(), MaterialTheme.colorScheme.primary, MaterialTheme.colorScheme.onPrimary)
                else if (g.confidence != Confidence.Confirmed) ConfidenceLabel(g.confidence)
            }
            Note(g.detail)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.weight(1f)) { Text(if (staged) tr("In Review") else g.count, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.labelLarge) }
                if (staged) TextButton({ api.undo(g.op) }, ButtonDefaults.shapes()) { Text(tr("Undo")) }
                else FilledTonalButton({ preview(g.id) }, ButtonDefaults.shapes()) { Text(tr("Preview")) }
            }
        }
    }
}
