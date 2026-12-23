package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.staggeredgrid.LazyVerticalStaggeredGrid
import androidx.compose.foundation.lazy.staggeredgrid.StaggeredGridCells
import androidx.compose.foundation.lazy.staggeredgrid.StaggeredGridItemSpan
import androidx.compose.foundation.lazy.staggeredgrid.items
import androidx.compose.foundation.lazy.staggeredgrid.rememberLazyStaggeredGridState
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.WeaponUseRow
import io.github.scrimas.mhgusaveeditor.bridge.num
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Block
import io.github.scrimas.mhgusaveeditor.ui.ChangedDot
import io.github.scrimas.mhgusaveeditor.ui.Chip
import io.github.scrimas.mhgusaveeditor.ui.Chips
import io.github.scrimas.mhgusaveeditor.ui.ChoiceEntry
import io.github.scrimas.mhgusaveeditor.ui.Entries
import io.github.scrimas.mhgusaveeditor.ui.Entry
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Gutter
import io.github.scrimas.mhgusaveeditor.ui.Heading
import io.github.scrimas.mhgusaveeditor.ui.Note
import io.github.scrimas.mhgusaveeditor.ui.NumberEntry
import io.github.scrimas.mhgusaveeditor.ui.NumberField
import io.github.scrimas.mhgusaveeditor.ui.Sheet
import io.github.scrimas.mhgusaveeditor.ui.Swatch
import io.github.scrimas.mhgusaveeditor.ui.TextEntry
import io.github.scrimas.mhgusaveeditor.ui.Warning
import io.github.scrimas.mhgusaveeditor.ui.Was
import io.github.scrimas.mhgusaveeditor.ui.over
import kotlinx.coroutines.launch

/** Where the field that Review opened the page at is (it holds [landing]). */
private val landingSpot = BringIntoViewRequester()

@Composable
internal fun Modifier.landing(key: String) = if (Editor.api.highlight == key) bringIntoViewRequester(landingSpot) else this

/** Review opened the page at a field: [toSection] scrolls to its section, then the field comes into view. */
@Composable
internal fun LandingEffect(toSection: suspend (key: String) -> Unit) {
    val api = Editor.api
    val density = LocalDensity.current
    LaunchedEffect(api.jumpSeq) {
        val key = api.highlight
        if (key.isEmpty()) return@LaunchedEffect
        toSection(key)
        withFrameNanos {}
        // with room around it: the Review button floats over the page's bottom
        landingSpot.bringIntoView(with(density) { Rect(0f, -48.dp.toPx(), 1f, 220.dp.toPx()) })
    }
}

/** A group of settings of the page: its fields are those whose key begins with one of [keys]. */
private class Part(val title: String, val note: String, val keys: List<String>, val content: @Composable () -> Unit)

/** The hunter: who they are, how far they are, their looks and Guild Card, what they wear and use. */
@Composable
fun CharacterPage(pad: PaddingValues) {
    val parts = listOf(
        Part(tr("Hunter"), "", listOf("name", "hr", "funds", "wycademy", "playtime")) { Hunter() },
        Part(tr("Progress"), tr("The game raises star levels when every urgent quest of a level is cleared."),
            listOf("village-star", "hub-star", "quest-counter", "courier-points", "start-village", "housekeeper")) { Progress() },
        Part(tr("Appearance"), tr("As character creation sets it, numbered as the game shows it."), listOf("gender", "appearance")) { Appearance() },
        Part(tr("Guild Card"), tr("As the card editor in game sets them. Locked entries can be picked too: the card then says so."), listOf("card-")) { GuildCard() },
        Part(tr("Style and Hunter Arts"), tr("What you have on now. Loading a My Set in game replaces them with the set's."), listOf("arts")) {
            ArtsForm(-1, Editor.api.charArts, "arts")
        },
        Part(tr("Armor pigment"), tr("The colours of the armor you have on now. Each My Set keeps its own (Equipment, My Sets)."), listOf("pigment")) {
            PigmentForm(-1, Editor.api.charPigment, Editor.api.wasPigment, "pigment")
        },
        Part(tr("Village points"), tr("The game adds Low rank and G rank and caps the sum at 20,000."), listOf("points:")) { VillagePoints() },
        Part(tr("Hunting styles"), tr("Quests done with each style. Your Palico's lines name the most and least used."), listOf("style:")) { StyleUse() },
        Part(tr("Weapon usage"), tr("Quests completed with each weapon, as the Guild Card counts them. The largest total is the main weapon."), listOf("use:")) { WeaponUse() },
    )
    val grid = rememberLazyStaggeredGridState()
    val at by remember { derivedStateOf { grid.firstVisibleItemIndex } }
    val scope = rememberCoroutineScope()
    LandingEffect { key ->
        val i = parts.indexOfFirst { p -> p.keys.any(key::startsWith) }
        if (i >= 0) grid.scrollToItem(i)
    }
    Column {
        Chips(Modifier.padding(top = pad.calculateTopPadding())) {
            parts.forEachIndexed { i, p -> Chip(p.title, i == at) { scope.launch { grid.animateScrollToItem(i) } } }
        }
        LazyVerticalStaggeredGrid(
            StaggeredGridCells.Adaptive(340.dp),
            state = grid,
            contentPadding = PaddingValues(Gutter, 0.dp, Gutter, pad.calculateBottomPadding()),
            horizontalArrangement = Arrangement.spacedBy(Gutter),
        ) {
            items(parts) { p ->
                Column {
                    Heading(p.title)
                    Note(p.note, Modifier.padding(16.dp, 0.dp, 16.dp, 12.dp))
                    p.content()
                }
            }
            item(span = StaggeredGridItemSpan.FullLine) { Note(tr("Confirmed in game except where marked"), Modifier.padding(16.dp, 24.dp)) }
        }
    }
}

/** A number of the character: its [field] for the editor is its key too, unless [key] says otherwise. */
@Composable
private fun Count(label: String, field: String, value: Int, max: Int, was: String, index: Int, count: Int, min: Int = 0, sub: String = "", key: String = field) =
    NumberEntry(label, value, max, Modifier.landing(key), index, count, min, sub = sub, was = was, key = key) { Editor.api.setCharacter(field, it) }

@Composable
private fun Group(content: @Composable () -> Unit) = Column(verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) { content() }

@Composable
private fun Hunter() = Group {
    val api = Editor.api
    val c = api.character
    Block(Modifier.landing("name"), 0, 7, "name") {
        TextEntry(tr("Name"), c.name) { api.setName(it) }
        Note(tr("Written to the save, the player record and the Guild Card."))
        Was(c.wasName, "name")
    }
    Count(tr("Hunter Rank"), "hr", c.hr, 999, c.wasHr, 1, 7, min = 1, sub = tr("Follows HR points"))
    Count(tr("HR points"), "hr-points", c.hrPoints, 9_999_999, c.wasHrPoints, 2, 7)
    Count(tr("Zenny"), "funds", c.funds, 9_999_999, c.wasFunds, 3, 7)
    Count(tr("Wycademy points"), "wycademy", c.wycademy, 9_999_999, c.wasWycademy, 4, 7)
    Count(tr("Hours played"), "play-h", c.playtimeH, 9999, "", 5, 7, key = "playtime")
    NumberEntry(tr("Minutes played"), c.playtimeM, 59, index = 6, count = 7, was = c.wasPlaytime, key = "playtime") { api.setCharacter("play-m", it) }
}

@Composable
private fun Progress() = Group {
    val api = Editor.api
    val c = api.character
    Count(tr("Village star level"), "village-star", c.villageStar, 10, c.wasVillageStar, 0, 6, min = 1)
    Count(tr("Hub star level"), "hub-star", c.hubStar, 13, c.wasHubStar, 1, 6)
    Count(tr("Quest counter"), "quest-counter", c.questCounter, 9_999_999, c.wasQuestCounter, 2, 6)
    Count(tr("Courier points"), "courier-points", c.courierPoints, 10_000, c.wasCourierPoints, 3, 6)
    ChoiceEntry(tr("Start in"), c.startPlaces, c.startVillage, Modifier.landing("start-village"), 4, 6, c.wasStartVillage, key = "start-village") { api.setCharacter("start-village", it) }
    ChoiceEntry(tr("Housekeeper"), c.housekeepers, c.housekeeper, Modifier.landing("housekeeper"), 5, 6, c.wasHousekeeper, key = "housekeeper") { api.setCharacter("housekeeper", it) }
}

@Composable
private fun Appearance() = Column(Modifier.landing("appearance"), Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) {
    val api = Editor.api
    val a = api.appearance
    val key = "appearance"
    val staged = a.wasAppearance.isNotEmpty() || a.warnAppearance.isNotEmpty()
    val n = 7 + a.colours.size + if (staged) 1 else 0
    ChoiceEntry(tr("Body"), listOf(tr("Type 1 (male)"), tr("Type 2 (female)")), a.gender, Modifier.landing("gender"), 0, n, a.wasGender, a.warnGender, "gender") { api.setLook("gender", it) }
    ChoiceEntry(tr("Face"), api.lookFaces, a.face, index = 1, count = n, key = key) { api.setLook("face", it) }
    ChoiceEntry(tr("Hairstyle"), api.lookHairstyles, a.hair, index = 2, count = n, key = key) { api.setLook("hair", it) }
    // voices are stored from 1
    ChoiceEntry(tr("Voice"), api.lookVoices, a.voice - 1, index = 3, count = n, key = key) { api.setLook("voice", it + 1) }
    ChoiceEntry(tr("Eye colour"), api.lookEyeColours, a.eyes, index = 4, count = n, key = key) { api.setLook("eyes", it) }
    ChoiceEntry(tr("Features"), api.lookFeatures, a.features, index = 5, count = n, key = key) { api.setLook("features", it) }
    ChoiceEntry(tr("Clothing"), api.lookClothing, a.clothing, index = 6, count = n, key = key) { api.setLook("clothing", it) }
    a.colours.forEachIndexed { i, c ->
        Entry(c.label, index = 7 + i, count = n, sub = c.hex, key = key, leading = { Swatch(c.colour) }) { pickColour(c.label, c.colour) { api.setLookColour(c.key, it) } }
    }
    if (staged) Block(index = n - 1, count = n, key = key) {
        Warning(a.warnAppearance)
        Was(a.wasAppearance, key)
    }
    if (a.wasGender.isEmpty()) Note(tr("Some armour is made for one body type only: check what you wear after changing it."), Modifier.padding(16.dp, 8.dp))
}

@Composable
private fun GuildCard() = Group {
    val api = Editor.api
    val c = api.card
    Surface(Modifier.fillMaxWidth().padding(bottom = 10.dp).landing("card-title"), MaterialTheme.shapes.extraLarge, MaterialTheme.colorScheme.tertiaryContainer) {
        Column(Modifier.padding(20.dp), Arrangement.spacedBy(4.dp)) {
            Text(c.title, style = MaterialTheme.typography.headlineSmallEmphasized)
            if (c.greeting.isNotEmpty()) Text("“${c.greeting}”", style = MaterialTheme.typography.bodyMedium)
        }
    }
    val title = tr("Title")
    ChoiceEntry(title, api.gcWords, c.word1, index = 0, count = 6, key = "card-title") { api.setCard("word1", it) }
    ChoiceEntry(title, api.gcLinks, c.link, index = 1, count = 6, key = "card-title") { api.setCard("link", it) }
    ChoiceEntry(title, api.gcWords, c.word2, index = 2, count = 6, was = c.wasTitle, warning = c.warnTitle, key = "card-title") { api.setCard("word2", it) }
    Block(Modifier.landing("card-greeting"), 3, 6, "card-greeting") {
        TextEntry(tr("Greeting"), c.greeting) { api.setGreeting(it) }
        Was(c.wasGreeting, "card-greeting")
    }
    ChoiceEntry(tr("Scene"), api.gcScenes, c.scene, Modifier.landing("card-scene"), 4, 6, c.wasScene, c.warnScene, "card-scene") { api.setCard("scene", it) }
    ChoiceEntry(tr("Pose"), api.gcPoses, c.pose, Modifier.landing("card-pose"), 5, 6, c.wasPose, c.warnPose, "card-pose") { api.setCard("pose", it) }
}

@Composable
private fun VillagePoints() {
    val c = Editor.api.character
    val villages = listOf(tr("Bherna"), tr("Kokoto"), tr("Pokke"), tr("Yukumo"))
    Entries(villages.size) { v ->
        Block(index = v, count = villages.size) {
            Text(villages[v], style = MaterialTheme.typography.titleMediumEmphasized)
            Points(tr("Low rank"), "lr$v", "points:lr$v", c.pointsLr.getOrElse(v) { 0 }, c.wasLr.getOrElse(v) { "" })
            Points(tr("G rank"), "g$v", "points:g$v", c.pointsG.getOrElse(v) { 0 }, c.wasG.getOrElse(v) { "" })
        }
    }
}

@Composable
private fun Points(label: String, field: String, key: String, value: Int, was: String) = Column(Modifier.landing(key)) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        Note(label)
        if (was.isNotEmpty()) ChangedDot()
    }
    NumberField(value, 20_000, label = label) { Editor.api.setCharacter(field, it) }
    Was(was, key)
}

@Composable
private fun StyleUse() {
    val c = Editor.api.character
    val styles = listOf(tr("Guild Style"), tr("Striker Style"), tr("Aerial Style"), tr("Adept Style"), tr("Alchemy Style"), tr("Valor Style"))
    Entries(styles.size) { k -> Count(styles[k], "style:$k", c.styleUse.getOrElse(k) { 0 }, 9999, c.wasStyle.getOrElse(k) { "" }, k, styles.size) }
}

/** Each weapon's total; a tap opens its three counts. */
@Composable
private fun WeaponUse() {
    val rows = Editor.api.character.weaponUse
    val lit = Editor.api.highlight
    Entries(rows.size) { i ->
        val w = rows[i]
        val key = if (lit.startsWith("use:") && lit.endsWith(":${w.index}")) lit else "use:${w.index}"
        Entry(
            w.name, Modifier.landing(key), i, rows.size,
            sub = tr("Village {} · Hub {} · Arena {}", num(w.counts[0]), num(w.counts[1]), num(w.counts[2])), key = key, changed = w.was.any { it.isNotEmpty() },
            trailing = {
                if (w.main) Glyph(R.drawable.ic_star, tr("Main weapon"), Modifier.size(20.dp), MaterialTheme.colorScheme.primary)
                Text(num(w.total), style = MaterialTheme.typography.titleMediumEmphasized)
            },
        ) { weaponSheet(w) }
    }
}

private fun weaponSheet(of: WeaponUseRow) = over {
    val venues = listOf(tr("Village"), tr("Hub"), tr("Arena"))
    val w = Editor.api.character.weaponUse.firstOrNull { it.index == of.index } ?: of
    Sheet(w.name, tr("All") + " " + num(w.total)) {
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = Gutter).padding(bottom = 24.dp)) {
            Entries(venues.size) { v ->
                val key = "use:$v:${w.index}"
                NumberEntry(venues[v], w.counts[v], 9999, index = v, count = venues.size, was = w.was[v], key = key) { Editor.api.setCharacter(key, it) }
            }
        }
    }
}
