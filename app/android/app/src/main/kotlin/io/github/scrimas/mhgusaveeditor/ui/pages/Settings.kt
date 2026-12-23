package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Badge
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.LinearWavyProgressIndicator
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.colorResource
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.ChangeLine
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.VersionRow
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.bridge.trn
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.FullScreen
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.Loading
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.Segments
import io.github.scrimas.mhgusaveeditor.ui.Sheet
import io.github.scrimas.mhgusaveeditor.ui.SwitchEntry
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.entries
import io.github.scrimas.mhgusaveeditor.ui.over

private const val REPOSITORY = "github.com/Scrimas/MHGU-Save-editor"

fun openSettings() = over {
    FullScreen(tr("Settings")) { SettingsList(it) }
}

/** Appearance, Safety, Saves, Updates. The desktop's emulator check and folders are left out: Android gives the app none of them. */
@Composable
private fun SettingsList(pad: PaddingValues) {
    val api = Editor.api
    val s = api.settings
    fun set(key: String, on: Boolean) = api.setSetting(key, if (on) 1 else 0)
    FormColumn(pad) {
        Heading(tr("Appearance"))
        Block(index = 0, count = 4) {
            Text(tr("Theme"), style = MaterialTheme.typography.bodyLarge)
            Segments(listOf(tr("System"), tr("Light"), tr("Dark")), s.theme) { api.setSetting("theme", it) }
        }
        ChoiceEntry(tr("Language"), s.languages, s.language, index = 1, count = 4) { api.setSetting("language", it) }
        ChoiceEntry(tr("Start on"), listOf(tr("Overview"), tr("The last page used")), s.startPage, index = 2, count = 4, sub = tr("The page shown when a save opens")) {
            api.setSetting("start-page", it)
        }
        SwitchEntry(tr("Animations"), s.animations, index = 3, count = 4, sub = tr("Page switches, cards moving to their new place, slides and fades.")) { set("animations", it) }

        Heading(tr("Safety"))
        SwitchEntry(
            tr("Confirmed changes only"), s.confirmedOnly,
            sub = tr("Changes tagged Derived (worked out from the game's code, not yet checked in game) are refused. Changes already in Review stay."),
        ) { set("confirmed-only", it) }

        Heading(tr("Saves"))
        SwitchEntry(tr("Open the last save on start"), s.reopen, index = 0, count = 5) { set("reopen", it) }
        SwitchEntry(tr("Take a snapshot before writing"), s.snapshotFirst, index = 1, count = 5, sub = tr("Write starts with this ticked.")) { set("snapshot-first", it) }
        SwitchEntry(
            tr("Take a snapshot when a save opens"), s.snapshotOnOpen, index = 2, count = 5,
            sub = tr("Once per save and day: the save as it was before the day's changes is always kept."),
        ) { set("snapshot-on-open", it) }
        ChoiceEntry(
            tr("Keep per save"), listOf(tr("All")) + listOf(5, 10, 20, 50).map { tr("Last {}", it) }, s.keep, index = 3, count = 5,
            sub = tr("After each new snapshot, the oldest beyond this number are deleted."),
        ) { api.setSetting("keep", it) }
        Entry(
            tr("Recent saves"), index = 4, count = 5,
            sub = if (s.recent == 0) tr("None yet") else trn("{n} save listed on the Open page", "{n} saves listed on the Open page", s.recent),
            trailing = { TextButton(api::clearRecent, ButtonDefaults.shapes(), enabled = s.recent > 0) { Text(tr("Clear")) } },
        )

        Heading(tr("Updates"))
        val update = api.update
        val checking = update.state == "checking"
        Entry(
            tr("Version"), index = 0, count = 4, sub = update.status,
            trailing = {
                // a newer version found: its sheet again
                if (update.version.isNotEmpty() && !checking) TextButton({ api.updateOpen = true }, ButtonDefaults.shapes()) { Text(tr("Update…")) }
                else TextButton(api::checkUpdate, ButtonDefaults.shapes(), enabled = !checking) { Text(tr("Check now")) }
            },
        )
        SwitchEntry(
            tr("Check for a new version on start"), s.checkUpdates, index = 1, count = 4,
            sub = tr("Asks GitHub for the latest release. Nothing is downloaded until you choose to update."),
        ) { set("check-updates", it) }
        SwitchEntry(
            tr("Show what changed after an update"), s.showChanges, index = 2, count = 4,
            sub = tr("Once, on the first start of a new version: the changes since the version before, from GitHub."),
        ) { set("show-changes", it) }
        Entry(tr("Updates and versions"), index = 3, count = 4, trailing = { Glyph(R.drawable.ic_chevron_right) }) { openVersions() }
    }
}

/** Every published release. */
private fun openVersions() {
    // the list is read from GitHub the first time section 5 shows (views/update_ui.rs)
    Editor.api.settingsSection = 5
    Editor.api.settingsSectionShown()
    over {
        FullScreen(tr("Updates and versions")) { pad -> Versions(pad) }
    }
}

@Composable
private fun Versions(pad: PaddingValues) {
    val api = Editor.api
    val versions = api.versions
    Box(Modifier.fillMaxSize(), Alignment.TopCenter) {
        LazyColumn(Modifier.widthIn(max = 672.dp).fillMaxSize(), contentPadding = pad) {
            item {
                Column(Modifier.padding(horizontal = 16.dp)) {
                    Heading(tr("Other versions"))
                    Note(tr("Every published release, with what changed. Android installs only newer versions over the app."), Modifier.padding(16.dp, 0.dp, 16.dp, 16.dp))
                    Note(api.versionsStatus, Modifier.padding(16.dp, 0.dp, 16.dp, 16.dp))
                }
            }
            if (api.versionsLoading) item { Loading() }
            entries(versions, { it.version }) { i, v ->
                Entry(
                    v.version, index = i, count = versions.size, sub = detail(v),
                    trailing = if (!v.current && !v.latest) null else ({
                        val colors = MaterialTheme.colorScheme
                        Badge(
                            containerColor = if (v.current) colors.surfaceContainerHighest else colors.primary,
                            contentColor = if (v.current) colors.onSurfaceVariant else colors.onPrimary,
                        ) { Text(if (v.current) tr("Installed") else tr("Latest"), Modifier.padding(4.dp)) }
                    }),
                ) {
                    api.pickVersion(i)
                    openVersion(i)
                }
            }
        }
    }
}

/** A release's date, and its download's size when it has a file for Android. */
private fun detail(v: VersionRow) = if (v.size.isNotEmpty() && v.size != "—") "${v.date} · ${v.size}" else v.date

/** Version [i] of the list: what changes from the installed one to it, its release page. */
private fun openVersion(i: Int) = over {
    val api = Editor.api
    val v = api.versions[i]
    Sheet(v.version, detail(v)) {
        LazyColumn(Modifier.weight(1f, false)) {
            if (v.current) item { Note(tr("This is the version installed."), Modifier.padding(horizontal = 24.dp)) }
            // (the editor's changes are the previous pick's until it has taken this one)
            if (api.versionSel != i) {
                item { Loading() }
            } else {
                item { Note(api.versionChangesStatus, Modifier.padding(horizontal = 24.dp)) }
                changes(api.versionChanges)
            }
        }
        FlowRow(Modifier.fillMaxWidth().padding(24.dp, 16.dp), Arrangement.spacedBy(8.dp, Alignment.End)) {
            OutlinedButton({ api.versionPage(i) }, ButtonDefaults.shapes()) { Text(tr("Release page")) }
            if (v.installable) {
                Button(
                    {
                        close()
                        api.installVersion(i)
                    },
                    ButtonDefaults.shapes(),
                ) { Text(tr("Download and install")) }
            }
        }
    }
}

/** Release notes: headings and their points. */
private fun LazyListScope.changes(lines: List<ChangeLine>) = items(lines) { c ->
    Text(
        if (c.head) c.text else "• ${c.text}",
        Modifier.padding(24.dp, if (c.head) 8.dp else 3.dp, 24.dp, 3.dp),
        if (c.head) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
        style = if (c.head) MaterialTheme.typography.titleSmallEmphasized else MaterialTheme.typography.bodyMedium,
    )
}

fun openAbout() = over {
    Sheet {
        Column(
            Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(24.dp, 0.dp, 24.dp, 32.dp),
            Arrangement.spacedBy(12.dp), Alignment.CenterHorizontally,
        ) {
            // the launcher icon: the middle 72 of its 108 dp show
            Box(Modifier.size(96.dp).clip(MaterialShapes.Cookie12Sided.toShape()).background(colorResource(R.color.ic_background)), Alignment.Center) {
                Image(painterResource(R.drawable.ic_launcher_foreground), null, Modifier.requiredSize(144.dp))
            }
            Text(tr("MHGU Save Editor"), style = MaterialTheme.typography.headlineSmallEmphasized, textAlign = TextAlign.Center)
            Note(Editor.api.buildInfo, align = TextAlign.Center)
            Text(tr("A save editor for Monster Hunter Generations Ultimate. Free software under the GNU GPL, version 3 or later."), textAlign = TextAlign.Center)
            Entry(REPOSITORY, leading = { Glyph(R.drawable.ic_open_in) }) { Editor.host.openUrl("https://$REPOSITORY") }
            Note(tr("Built with Jetpack Compose and Material Components, Apache License 2.0."), align = TextAlign.Center)
        }
    }
}

/** The update found or picked, with its download's progress, and once after an update what changed. */
@Composable
fun UpdateSheets() {
    val api = Editor.api
    val u = api.update
    val downloading = u.state == "downloading"
    Sheet(
        api.updateOpen,
        {
            if (downloading) {
                api.cancelUpdate()
            } else {
                api.updateOpen = false
                api.updateClosed()
            }
        },
        title = if (u.older) tr("Go back to {}?", u.version) else tr("Version {} is available", u.version),
    ) { Update() }
    Sheet(api.newsTitle.isNotEmpty(), { api.newsTitle = "" }, title = keptText(api.newsTitle)) {
        LazyColumn(Modifier.weight(1f, false)) { changes(api.news) }
        OutlinedButton(api::newsPage, ButtonDefaults.shapes(), Modifier.align(Alignment.End).padding(24.dp, 16.dp)) { Text(tr("Release notes")) }
    }
}

@Composable
private fun Update() {
    val api = Editor.api
    val u = api.update
    val downloading = u.state == "downloading"
    val busy = downloading || u.state == "installing"
    Column(Modifier.verticalScroll(rememberScrollState()).padding(24.dp, 0.dp, 24.dp, 24.dp), Arrangement.spacedBy(16.dp)) {
        Text(u.body, color = MaterialTheme.colorScheme.onSurfaceVariant)
        if (downloading) {
            val progress by animateFloatAsState(u.progress, MaterialTheme.motionScheme.slowSpatialSpec(), label = "download")
            LinearWavyProgressIndicator({ progress }, Modifier.fillMaxWidth())
        }
        if (u.state == "installing") LinearWavyProgressIndicator(Modifier.fillMaxWidth())
        // installing closes the editor
        if (u.canInstall && !busy && api.changeCount > 0) Warning(tr("Write or undo the staged changes first: installing closes the editor."))
        FlowRow(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp, Alignment.End)) {
            TextButton(api::updatePage, ButtonDefaults.shapes()) { Text(tr("Release notes")) }
            if (downloading) OutlinedButton(api::cancelUpdate, ButtonDefaults.shapes()) { Text(tr("Cancel")) }
            if (u.canInstall && !busy && u.state != "ready") {
                Button(api::installUpdate, ButtonDefaults.shapes(), enabled = api.changeCount == 0) {
                    Text(if (u.state == "failed") tr("Try again") else tr("Download and install"))
                }
            }
        }
    }
}
