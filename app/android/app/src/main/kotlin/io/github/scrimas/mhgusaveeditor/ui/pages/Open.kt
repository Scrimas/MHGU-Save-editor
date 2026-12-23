package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.annotation.DrawableRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.num
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.ExpandedFrom
import io.github.scrimas.mhgusaveeditor.ui.FullScreen
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.GlyphButton
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.Overlay
import io.github.scrimas.mhgusaveeditor.ui.ShapeIcon
import io.github.scrimas.mhgusaveeditor.ui.Sheet
import io.github.scrimas.mhgusaveeditor.ui.over
import io.github.scrimas.mhgusaveeditor.ui.pageColor

/** Where a save is picked: the whole app while none is open, else a screen over it ([over]) until another one opens. */
@Composable
fun OpenScreen(over: Overlay? = null) {
    if (over != null) {
        over.CloseOnOpen()
        over.FullScreen(tr("Open save…")) { Ways(it) }
        return
    }
    Scaffold(
        topBar = {
            TopAppBar(
                {},
                actions = {
                    GlyphButton(R.drawable.ic_settings, tr("Settings")) { openSettings() }
                    GlyphButton(R.drawable.ic_about, tr("About")) { openAbout() }
                },
                colors = TopAppBarDefaults.topAppBarColors(pageColor, pageColor),
            )
        },
        containerColor = pageColor,
    ) { Ways(it) }
}

/** A scrolling column of a form's width, in the middle of a wider window. */
@Composable
internal fun FormColumn(pad: PaddingValues, content: @Composable ColumnScope.() -> Unit) =
    Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(pad).padding(horizontal = Gutter).padding(bottom = 24.dp), Alignment.TopCenter) {
        Column(Modifier.widthIn(max = 640.dp).fillMaxWidth(), Arrangement.spacedBy(ListItemDefaults.SegmentedGap), content = content)
    }

/** Closes the overlay once another save opens. */
@Composable
private fun Overlay.CloseOnOpen() {
    val opened = remember { Editor.api.filePath }
    val now = Editor.api.filePath
    LaunchedEffect(now) { if (now != opened) close() }
}

@Composable
private fun Ways(pad: PaddingValues) {
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val wide = maxWidth >= ExpandedFrom
        Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(pad).padding(horizontal = Gutter).padding(bottom = 24.dp), Alignment.TopCenter) {
            if (wide) {
                Row(Modifier.widthIn(max = 1100.dp), Arrangement.spacedBy(32.dp)) {
                    Column(Modifier.weight(1f)) { Welcome() }
                    Column(Modifier.weight(1f)) { OtherWays() }
                }
            } else {
                Column(Modifier.widthIn(max = 640.dp)) {
                    Welcome()
                    OtherWays()
                }
            }
        }
    }
}

/** The greeting and the main way in: MHGU Recomp's folder. */
@Composable
private fun Welcome() {
    val colors = MaterialTheme.colorScheme
    Column(Modifier.padding(8.dp, 8.dp, 8.dp, 24.dp), Arrangement.spacedBy(12.dp)) {
        Box(Modifier.size(80.dp).clip(MaterialShapes.Cookie12Sided.toShape()).background(colors.tertiaryContainer), Alignment.Center) {
            Glyph(R.drawable.ic_folder, modifier = Modifier.size(36.dp), tint = colors.onTertiaryContainer)
        }
        Text(tr("Open a save"), style = MaterialTheme.typography.displaySmallEmphasized)
        Note(tr("Pick the save of Monster Hunter Generations Ultimate. Nothing is written until you press Write."))
    }
    Surface(Modifier.fillMaxWidth(), MaterialTheme.shapes.extraLarge, colors.primaryContainer) {
        Column(Modifier.padding(20.dp), Arrangement.spacedBy(12.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
                ShapeIcon(R.drawable.ic_folder, MaterialShapes.Sunny.toShape(), colors.primary, colors.onPrimary)
                Column(Modifier.weight(1f)) {
                    Text(tr("MHGU Recomp folder"), style = MaterialTheme.typography.titleLargeEmphasized)
                    Text(tr("Recommended"), style = MaterialTheme.typography.labelLarge)
                }
            }
            Text(tr("Set the Recomp's Save folder to a shared folder once, then pick that folder here. The editor reads and writes the save in it directly."))
            PickFolder()
            TextButton(::openGuide, ButtonDefaults.shapes(), Modifier.align(Alignment.CenterHorizontally), colors = ButtonDefaults.textButtonColors(contentColor = colors.onPrimaryContainer)) {
                Text(tr("How to set it up"))
            }
        }
    }
}

/** Export and import, any system file, the saves opened before, and what to know before writing. */
@Composable
private fun OtherWays() {
    val api = Editor.api
    Heading(tr("Other ways"))
    Column(verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) {
        Entry(
            tr("Export and import"), index = 0, count = 2, sub = tr("In MHGU Recomp, Export save. Here, open that system file and Write. Then Import save in the Recomp."),
            leading = { ShapeIcon(R.drawable.ic_swap) }, onClick = ::openExportImport,
        )
        Entry(
            tr("Any system file"), index = 1, count = 2, sub = tr("An emulator's save copied out (Eden, Citron, Sudachi…), or a JKSV or Checkpoint backup from a Switch."),
            leading = { ShapeIcon(R.drawable.ic_file) }, onClick = api::openDialog,
        )
    }
    val recent = api.recent
    if (recent.isNotEmpty()) {
        Heading(tr("Recent saves"))
        Entries(recent.size) { i ->
            val s = recent[i]
            Entry(
                s.title, index = i, count = recent.size, overline = s.`when`, sub = listOf(s.sub, s.short).filter { it.isNotEmpty() }.joinToString("\n"),
                leading = { ShapeIcon(R.drawable.ic_folder) },
            ) { api.openPath(s.path) }
        }
    }
    if (api.warning.isNotEmpty()) {
        Surface(Modifier.fillMaxWidth().padding(top = 16.dp), MaterialTheme.shapes.large, MaterialTheme.colorScheme.errorContainer) {
            Line(R.drawable.ic_warning, api.warning, Modifier.padding(16.dp))
        }
    }
    Line(R.drawable.ic_info, tr("Close the game before writing: it overwrites the save when it exits."), Modifier.padding(8.dp, 16.dp), MaterialTheme.colorScheme.onSurfaceVariant)
    Text(api.buildInfo, Modifier.padding(horizontal = 8.dp), MaterialTheme.colorScheme.outline, style = MaterialTheme.typography.labelSmall)
}

@Composable
private fun Line(@DrawableRes icon: Int, text: String, modifier: Modifier, color: Color = MaterialTheme.colorScheme.onErrorContainer) =
    Row(modifier, Arrangement.spacedBy(12.dp)) {
        Glyph(icon, modifier = Modifier.size(20.dp), tint = color)
        Text(text, color = color, style = MaterialTheme.typography.bodyMedium)
    }

/** The main action: Android's folder picker. */
@Composable
private fun PickFolder(modifier: Modifier = Modifier) {
    val height = ButtonDefaults.MediumContainerHeight
    Button(Editor.api::openTree, ButtonDefaults.shapesFor(height), modifier.fillMaxWidth().heightIn(height), contentPadding = ButtonDefaults.contentPaddingFor(height)) {
        Text(tr("Pick the save folder"), style = ButtonDefaults.textStyleFor(height))
    }
}

/** A numbered step of a guide. */
@Composable
private fun Step(index: Int, count: Int, title: String, overline: String = "", text: String = "") =
    Entry(
        title, index = index, count = count, overline = overline, sub = text,
        leading = {
            Box(Modifier.size(40.dp).clip(MaterialShapes.Cookie9Sided.toShape()).background(MaterialTheme.colorScheme.primaryContainer), Alignment.Center) {
                Text(num(index + 1), color = MaterialTheme.colorScheme.onPrimaryContainer, style = MaterialTheme.typography.titleMediumEmphasized)
            }
        },
    )

/** How to set up MHGU Recomp's shared folder. */
private fun openGuide() = over {
    CloseOnOpen()
    FullScreen(tr("MHGU Recomp folder"), bottom = {
        Box(Modifier.fillMaxWidth().navigationBarsPadding().padding(Gutter, 12.dp), Alignment.Center) { PickFolder(Modifier.widthIn(max = 608.dp)) }
    }) { pad ->
        FormColumn(pad) {
            Note(tr("Android keeps each app's folder private, so the save needs a shared folder. You do this once."), Modifier.padding(8.dp, 0.dp, 8.dp, 16.dp))
            Step(0, 3, tr("Settings › Android › Save folder"), tr("In MHGU Recomp"), tr("Make a folder in Download, for example MHGU, and pick it. The Recomp then keeps its save there, in save_0."))
            Step(1, 3, tr("Pick that folder"), tr("Here"), tr("Android's folder picker opens. Go to Download › MHGU, tap Use this folder, then Allow. Download itself can't be picked."))
            Step(2, 3, tr("The save opens"), tr("Done"), tr("The editor reads and writes save_0/system and system_backup directly. Before Write, use Exit game in the Recomp: it overwrites the save when it exits."))
        }
    }
}

/** How Export and import works, then the file picker. */
private fun openExportImport() = over {
    Sheet(tr("Export and import")) {
        val steps = listOf(
            tr("In MHGU Recomp: Settings › Android › Export save, into a folder such as Download."),
            tr("Here: open the system file it made, edit, and Write."),
            tr("In MHGU Recomp: Import save, and pick the same system and system_backup files."),
        )
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = Gutter).padding(bottom = 24.dp), Arrangement.spacedBy(16.dp)) {
            Entries(steps.size) { Step(it, steps.size, steps[it]) }
            Button(
                {
                    close()
                    Editor.api.openDialog()
                },
                ButtonDefaults.shapes(), Modifier.align(Alignment.End),
            ) { Text(tr("Open the system file")) }
        }
    }
}
