package io.github.scrimas.mhgusaveeditor.ui.pages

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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.Confidence
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.InfoRow
import io.github.scrimas.mhgusaveeditor.bridge.LookRow
import io.github.scrimas.mhgusaveeditor.bridge.OptionRow
import io.github.scrimas.mhgusaveeditor.bridge.PalicoDetail
import io.github.scrimas.mhgusaveeditor.bridge.PalicoEntry
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.ConfidenceLabel
import io.github.scrimas.mhgusaveeditor.ui.Empty
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.GlyphButton
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.ListDetail
import io.github.scrimas.mhgusaveeditor.ui.ListSearch
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.NumberEntry
import io.github.scrimas.mhgusaveeditor.ui.SearchField
import io.github.scrimas.mhgusaveeditor.ui.ShapeIcon
import io.github.scrimas.mhgusaveeditor.ui.Swatch
import io.github.scrimas.mhgusaveeditor.ui.TextEntry
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.Was
import io.github.scrimas.mhgusaveeditor.ui.choose
import io.github.scrimas.mhgusaveeditor.ui.entries

/** My Palicoes and For hire (a list and the one picked), Team and Dojo, StreetPass, Palico Scout. */
@Composable
fun PalicoesPage(tab: Int, api: Api, pad: PaddingValues) = when (tab) {
    0, 1 -> Palicoes(tab, api, pad)
    3 -> StreetPass(api, pad)
    else -> Fields(tab, api, pad)
}

@Composable
private fun Palicoes(tab: Int, api: Api, pad: PaddingValues) {
    var open by rememberSaveable { mutableStateOf(false) }
    val focus = LocalFocusManager.current
    LaunchedEffect(Editor.api.jumpSeq) { if (Editor.api.highlight.startsWith("palico:")) open = true }
    ListDetail(open, { open = false }, detail = { wide ->
        val p = api.palico
        if (p.index >= 0) key(p.index) { Detail(p, pad, if (wide) null else ({ open = false })) }
        else Box(Modifier.fillMaxSize(), Alignment.Center) { Empty(tr("Pick a Palico to edit it."), icon = R.drawable.ic_paw) }
    }) { wide ->
        PalicoList(tab, api, pad, wide) {
            // a text being typed belongs to the Palico shown: it is handed over first
            focus.clearFocus()
            api.selectPalico(it)
            open = true
        }
    }
}

@Composable
private fun PalicoList(tab: Int, api: Api, pad: PaddingValues, wide: Boolean, onPick: (Int) -> Unit) {
    val rows = api.palicoes
    Column(Modifier.fillMaxSize()) {
        ListSearch { SearchField(Editor.api.palicoSearch, tr("Search Palicoes"), Modifier.padding(Gutter, pad.calculateTopPadding(), Gutter, 0.dp)) { api.filterPalicoes(it) } }
        LazyColumn(state = rememberLazyListState(), contentPadding = PaddingValues(top = 12.dp, bottom = pad.calculateBottomPadding())) {
            if (tab == 0) item(contentType = "import") {
                FilledTonalButton({ api.palicoImport() }, ButtonDefaults.shapes(), Modifier.padding(Gutter, 0.dp, Gutter, 12.dp)) {
                    Glyph(R.drawable.ic_add, modifier = Modifier.padding(end = 8.dp).size(20.dp))
                    Text(tr("Import Palico…"))
                }
            } else item(contentType = "note") { Note(api.palicoNote, Modifier.padding(32.dp, 0.dp, 32.dp, 12.dp)) }
            if (rows.isEmpty()) item(contentType = "empty") {
                if (Editor.api.palicoSearch.isEmpty()) Empty(tr("No Palicoes in this save."), icon = R.drawable.ic_paw) else Empty(tr("No Palico matches the search."))
            }
            entries(rows, { it.index }) { i, p ->
                val on = wide && p.index == api.palico.index
                Entry(
                    p.name, index = i, count = rows.size, sub = p.sub, changed = p.changed, selected = on,
                    leading = {
                        val colors = MaterialTheme.colorScheme
                        if (on) ShapeIcon(R.drawable.ic_paw, MaterialShapes.Sunny.toShape(), colors.primary, colors.onPrimary) else ShapeIcon(R.drawable.ic_paw)
                    },
                    trailing = if (wide) null else ({ Glyph(R.drawable.ic_chevron_right) }),
                ) { onPick(p.index) }
            }
        }
    }
}

private val sections = listOf("name level exp bias target greeting owner", "moves", "skills", "looks").map { it.split(" ") }

/** The Palico [p]; [onBack] when it covers the list. */
@Composable
private fun Detail(p: PalicoDetail, pad: PaddingValues, onBack: (() -> Unit)?) {
    val state = rememberLazyListState()
    val key = "palico:${p.index}:"
    LandingEffect { lit ->
        val i = sections.indexOfFirst { lit.removePrefix(key) in it }
        if (i >= 0) state.scrollToItem(i + 1)
    }
    LazyColumn(
        Modifier.fillMaxSize(), state, PaddingValues(Gutter, if (onBack == null) 16.dp else pad.calculateTopPadding(), Gutter, pad.calculateBottomPadding()),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        val width = Modifier.widthIn(max = 640.dp)
        item { Header(p, width, onBack) }
        item { Column(width) { About(p, key) } }
        item { Column(width) { Slots(tr("Support moves"), "moves", p.moveRows, p.movesUsed, p.wasMoves, p.warnMoves, key + "moves") } }
        item { Column(width) { Slots(tr("Skills"), "skills", p.skillRows, p.skillsUsed, p.wasSkills, p.warnSkills, key + "skills") } }
        item {
            Note(
                tr("Innate entries come with the forte; taught slots are the ones the Palico Dojo fills. The game draws the rest when the Palico is born."),
                width.padding(16.dp, 12.dp, 16.dp, 0.dp),
            )
        }
        item { Column(width) { Looks(p, key + "looks") } }
    }
}

@Composable
private fun Header(p: PalicoDetail, modifier: Modifier, onBack: (() -> Unit)?) = Column(modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp)) {
    val api = Editor.api
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        if (onBack != null) GlyphButton(R.drawable.ic_back, tr("Back"), onClick = onBack)
        else ShapeIcon(R.drawable.ic_paw, MaterialShapes.Sunny.toShape(), MaterialTheme.colorScheme.primary, MaterialTheme.colorScheme.onPrimary)
        Text(p.name, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.headlineSmallEmphasized)
    }
    // with the equipment it wears
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        api.otherCharacters.forEach { c ->
            OutlinedButton({ api.palicoCopy(c.slot) }, ButtonDefaults.shapes()) {
                Glyph(R.drawable.ic_copy, modifier = Modifier.padding(end = 8.dp).size(20.dp))
                Text(tr("Copy to {}", c.name))
            }
        }
        OutlinedButton({ api.palicoExport() }, ButtonDefaults.shapes()) {
            Glyph(R.drawable.ic_upload, modifier = Modifier.padding(end = 8.dp).size(20.dp))
            Text(tr("Export…"))
        }
    }
    if (p.warning.isNotEmpty()) Warning(tr("The game cannot make this: {}.", p.warning))
}

@Composable
private fun About(p: PalicoDetail, key: String) {
    val api = Editor.api
    // a field left because another Palico took this one's place must not write into that one
    fun text(field: String) = { t: String -> if (api.palico.index == p.index) api.setPalicoText(field, t) }
    Heading(tr("Palico"))
    Column(verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) {
        TextBlock(tr("Name"), p.name, p.wasName, key + "name", 0, text("name"))
        NumberEntry(tr("Level"), p.level, 99, Modifier.landing(key + "level"), 1, 7, 1, was = p.wasLevel, key = key + "level") { api.setPalico("level", it) }
        NumberEntry(
            tr("Experience"), p.exp, 9_999_999, Modifier.landing(key + "exp"), 2, 7,
            sub = tr("Separate from the level: the game does not recompute one from the other."), was = p.wasExp, key = key + "exp",
        ) { api.setPalico("exp", it) }
        ChoiceEntry(tr("Forte"), api.biases, p.bias, Modifier.landing(key + "bias"), 3, 7, p.wasBias, key = key + "bias") { api.setPalico("bias", it) }
        // targets are stored from 1
        ChoiceEntry(tr("Target"), api.palicoTargets, p.target - 1, Modifier.landing(key + "target"), 4, 7, p.wasTarget, key = key + "target") { api.setPalico("target", it + 1) }
        TextBlock(tr("Greeting"), p.greeting, p.wasGreeting, key + "greeting", 5, text("greeting"))
        TextBlock(tr("Original owner"), p.owner, p.wasOwner, key + "owner", 6, text("owner"))
    }
}

@Composable
private fun TextBlock(label: String, text: String, was: String, key: String, index: Int, onCommit: (String) -> Unit) = Block(Modifier.landing(key), index, 7, key) {
    TextEntry(label, text, onCommit = onCommit)
    Was(was, key)
}

/** The support moves or the skills ([kind]): a box equips each, a tap changes what its slot holds. */
@Composable
private fun Slots(title: String, kind: String, rows: List<PalicoEntry>, used: String, was: String, warning: String, key: String) = Column(Modifier.landing(key)) {
    val api = Editor.api
    Heading(title)
    Note(used, Modifier.padding(16.dp, 0.dp, 16.dp, 12.dp))
    Staged(was, if (warning.isEmpty()) "" else tr("The game unequips all of these when a quest starts: {}.", warning), key)
    Entries(rows.size) { i ->
        val e = rows[i]
        val equip = tr("Equip {}", e.name)
        Entry(
            e.name, index = i, count = rows.size, overline = e.note, key = key,
            leading = { Checkbox(e.on, { api.setPalicoEntry(kind, e.slot, e.id, it) }, Modifier.semantics { contentDescription = equip }, enabled = e.id != 0 && !e.locked) },
            trailing = if (e.fixed) null else ({ Glyph(R.drawable.ic_chevron_down) }),
            onClick = if (e.fixed) null else ({ choose(title, e.choices, e.pick) { api.setPalicoEntry(kind, e.slot, e.ids[it], e.on) } }),
        )
    }
}

/** What is staged for, or wrong with, a whole group: a block of its own over the group. */
@Composable
private fun Staged(was: String, warning: String, key: String) {
    if (was.isEmpty() && warning.isEmpty()) return
    Block(Modifier.padding(bottom = 8.dp), key = key) {
        Warning(warning)
        Was(was, key)
    }
}

@Composable
private fun Looks(p: PalicoDetail, key: String) = Column(Modifier.landing(key)) {
    val api = Editor.api
    Heading(tr("Looks"))
    Staged(p.wasLooks, if (p.warnLooks.isEmpty()) "" else tr("The game cannot make this: {}.", p.warnLooks), key)
    Entries(p.lookRows.size) { i ->
        val r = p.lookRows[i]
        if (r.isColour) Palette(r, i, p.lookRows.size, key)
        else ChoiceEntry(r.label, r.choices, r.index, index = i, count = p.lookRows.size, key = key) { api.setPalicoLook(r.key, it) }
    }
}

/** The colours the game has for a look. */
@Composable
private fun Palette(r: LookRow, index: Int, count: Int, key: String) = Block(index = index, count = count, key = key) {
    Text(r.label, style = MaterialTheme.typography.bodyLarge)
    FlowRow {
        r.swatches.forEachIndexed { i, c -> SwatchButton(c, tr("{}, colour {}", r.label, i + 1), i == r.index) { Editor.api.setPalicoLook(r.key, i) } }
        // a colour outside the palette, on its own at the end
        if (r.index < 0) Row(Modifier.size(width = 80.dp, height = 48.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
            Swatch(r.colour, selected = true)
            Glyph(R.drawable.ic_warning, tint = MaterialTheme.colorScheme.error)
        }
    }
}

/** Rows under their headings: a row whose head is not empty starts a section. */
private fun <T> sectioned(rows: List<T>, head: (T) -> String): List<List<T>> {
    val out = mutableListOf<MutableList<T>>()
    for (r in rows) if (out.isEmpty() || head(r).isNotEmpty()) out.add(mutableListOf(r)) else out.last().add(r)
    return out
}

/** Team and Dojo, Palico Scout: choices and counters, then what is read-only. */
@Composable
private fun Fields(tab: Int, api: Api, pad: PaddingValues) {
    val state = rememberLazyListState()
    val fields = remember(api.palicoFields) { sectioned(api.palicoFields, OptionRow::head) }
    val info = remember(api.palicoInfo) { sectioned(api.palicoInfo, InfoRow::head) }
    LandingEffect { key ->
        val i = fields.indexOfFirst { rows -> rows.any { it.id == key } }
        if (i >= 0) state.scrollToItem(i + 1)
    }
    LazyColumn(Modifier.fillMaxSize(), state, PaddingValues(Gutter, pad.calculateTopPadding(), Gutter, pad.calculateBottomPadding()), horizontalAlignment = Alignment.CenterHorizontally) {
        val width = Modifier.widthIn(max = 640.dp)
        // the Dojo count is Derived
        item { TabNote(api.palicoNote, tab == 2, width) }
        items(fields) { rows ->
            Column(width) {
                Heading(rows[0].head)
                Entries(rows.size) { i ->
                    val r = rows[i]
                    if (r.number) NumberEntry(r.name, r.value, r.max, Modifier.landing(r.id), i, rows.size, was = r.was, key = r.id) { api.setPalicoField(r.id, it) }
                    else ChoiceEntry(r.name, r.choices, r.value, Modifier.landing(r.id), i, rows.size, r.was, key = r.id) { api.setPalicoField(r.id, it) }
                }
            }
        }
        items(info) { rows ->
            Column(width) {
                Heading(rows[0].head)
                Entries(rows.size) { i -> Entry(rows[i].value, index = i, count = rows.size, overline = rows[i].name) }
            }
        }
    }
}

@Composable
private fun TabNote(text: String, derived: Boolean, modifier: Modifier) = Column(modifier.fillMaxWidth().padding(16.dp, 0.dp, 16.dp, 8.dp), Arrangement.spacedBy(4.dp)) {
    if (derived) ConfidenceLabel(Confidence.Derived)
    Note(text)
}

/** The Palico to send, and those received that wait in the inbox. */
@Composable
private fun StreetPass(api: Api, pad: PaddingValues) {
    val rows = api.palicoMail
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(Gutter, pad.calculateTopPadding(), Gutter, pad.calculateBottomPadding()), horizontalAlignment = Alignment.CenterHorizontally) {
        val width = Modifier.widthIn(max = 640.dp)
        item { TabNote(api.palicoNote, true, width) }
        if (rows.isEmpty()) item { Empty(tr("No StreetPass Palicoes."), icon = R.drawable.ic_paw) }
        items(rows.size, { rows[it].slot }, { "mail" }) { i ->
            val r = rows[i]
            Entry(
                r.name, width.animateItem().padding(bottom = ListItemDefaults.SegmentedGap), i, rows.size, overline = r.tag,
                sub = listOf(r.line1, r.line2, if (r.greeting.isEmpty()) "" else "“${r.greeting}”").filter { it.isNotEmpty() }.joinToString("\n"),
                leading = { ShapeIcon(R.drawable.ic_paw) },
                trailing = if (r.slot < 0) null else ({ GlyphButton(R.drawable.ic_delete, tr("Remove")) { api.removePalicoMail(r.slot) } }),
            )
        }
    }
}
