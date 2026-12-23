package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.staggeredgrid.LazyVerticalStaggeredGrid
import androidx.compose.foundation.lazy.staggeredgrid.StaggeredGridCells
import androidx.compose.foundation.lazy.staggeredgrid.StaggeredGridItemSpan
import androidx.compose.material3.Badge
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.CardRow
import io.github.scrimas.mhgusaveeditor.bridge.Confidence
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ConfidenceLabel
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.Page
import io.github.scrimas.mhgusaveeditor.ui.Was

/** A tab of Guild Cards: the Card List (0), the inbox (1), the Hunters for Hire (2, read-only), the blocked users (3). */
@Composable
fun CardsPage(tab: Int, api: Api, pad: PaddingValues) {
    val rows = api.cardRows
    LazyVerticalStaggeredGrid(
        StaggeredGridCells.Adaptive(340.dp),
        Modifier.fillMaxSize(),
        contentPadding = PaddingValues(Gutter, pad.calculateTopPadding(), Gutter, pad.calculateBottomPadding()),
        verticalItemSpacing = 8.dp,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        item(span = StaggeredGridItemSpan.FullLine) { Note(Page.Cards.note, Modifier.padding(horizontal = 8.dp)) }
        val was = api.wasCards
        // removing an inbox card and unblocking are Derived (the Switch game opens neither list offline)
        val derived = tab == 1 || tab == 3
        if (derived || was.isNotEmpty()) item(span = StaggeredGridItemSpan.FullLine) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (derived) Box(Modifier.padding(horizontal = 8.dp)) { ConfidenceLabel(Confidence.Derived) }
                if (was.isNotEmpty()) Block(key = api.wasCardsKey) { Was(was, api.wasCardsKey) }
            }
        }
        if (rows.isEmpty()) item(span = StaggeredGridItemSpan.FullLine) {
            val text = when (tab) {
                0 -> tr("No Guild Cards stored.")
                1 -> tr("The inbox is empty.")
                2 -> tr("No hunters for hire.")
                else -> tr("No one is blocked.")
            }
            Empty(text, icon = R.drawable.ic_card)
        }
        // (the Hunters for Hire have no slot: theirs is -1)
        items(rows.size, { i -> rows[i].slot.takeIf { it >= 0 } ?: (-1 - i) }) { HunterCard(rows[it], tab, Modifier.animateItem()) }
    }
}

@Composable
private fun HunterCard(c: CardRow, tab: Int, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    Surface(modifier.fillMaxWidth(), MaterialTheme.shapes.extraLarge, colors.surfaceBright) {
        Column(Modifier.padding(16.dp), Arrangement.spacedBy(4.dp)) {
            Row(Modifier.padding(bottom = 4.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
                Box(Modifier.size(44.dp).clip(MaterialShapes.Cookie9Sided.toShape()).background(colors.tertiaryContainer), Alignment.Center) {
                    Text(c.name.take(1), color = colors.onTertiaryContainer, style = MaterialTheme.typography.titleMediumEmphasized)
                }
                Text(c.name, Modifier.weight(1f), style = MaterialTheme.typography.titleMediumEmphasized)
                if (c.tag.isNotEmpty()) Badge(containerColor = colors.secondaryContainer, contentColor = colors.onSecondaryContainer) { Text(c.tag, Modifier.padding(4.dp)) }
            }
            Note(c.line1)
            Note(c.line2)
            if (c.greeting.isNotEmpty()) Text("“${c.greeting}”", color = colors.onSurfaceVariant, fontStyle = FontStyle.Italic, style = MaterialTheme.typography.bodyMedium)
            if (tab != 2) {
                FlowRow(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp, Alignment.End)) {
                    if (tab == 1) FilledTonalButton({ Editor.api.moveCard(c.slot) }, ButtonDefaults.shapes()) { Text(tr("Move to Card List")) }
                    TextButton(
                        { Editor.api.removeCard(c.slot) },
                        ButtonDefaults.shapes(),
                        colors = ButtonDefaults.textButtonColors(contentColor = if (tab == 3) colors.primary else colors.error),
                    ) { Text(if (tab == 3) tr("Unblock") else tr("Remove")) }
                }
            }
        }
    }
}
