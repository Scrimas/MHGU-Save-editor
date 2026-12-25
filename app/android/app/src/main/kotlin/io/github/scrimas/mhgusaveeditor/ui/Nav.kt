package io.github.scrimas.mhgusaveeditor.ui

import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.PrimaryScrollableTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Api
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.num
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.pages.CardsPage
import io.github.scrimas.mhgusaveeditor.ui.pages.CharacterPage
import io.github.scrimas.mhgusaveeditor.ui.pages.CollectionsPage
import io.github.scrimas.mhgusaveeditor.ui.pages.EquipmentPage
import io.github.scrimas.mhgusaveeditor.ui.pages.ItemsPage
import io.github.scrimas.mhgusaveeditor.ui.pages.MonstersPage
import io.github.scrimas.mhgusaveeditor.ui.pages.OptionsPage
import io.github.scrimas.mhgusaveeditor.ui.pages.OverviewPage
import io.github.scrimas.mhgusaveeditor.ui.pages.PalicoesPage
import io.github.scrimas.mhgusaveeditor.ui.pages.QuestsPage
import io.github.scrimas.mhgusaveeditor.ui.pages.RequestsPage
import io.github.scrimas.mhgusaveeditor.ui.pages.UnlocksPage
import kotlinx.coroutines.launch

/** A page of the editor. [count]: its place in `Api.pageCounts` (targets.rs, PAGES). */
enum class Page(val id: String, private val count: Int, @DrawableRes val icon: Int, @DrawableRes val iconOn: Int = icon) {
    Overview("overview", 0, R.drawable.ic_overview, R.drawable.ic_overview_filled),
    Items("items", 2, R.drawable.ic_items, R.drawable.ic_items_filled),
    Equipment("equipment", 3, R.drawable.ic_equipment, R.drawable.ic_equipment_filled),
    Quests("quests", 5, R.drawable.ic_quests, R.drawable.ic_quests_filled),
    Character("character", 1, R.drawable.ic_person),
    Palicoes("palicoes", 4, R.drawable.ic_paw),
    Requests("requests", 6, R.drawable.ic_request),
    Collections("collections", 7, R.drawable.ic_star),
    Unlocks("unlocks", 8, R.drawable.ic_unlock),
    Monsters("monsters", 9, R.drawable.ic_claw),
    Cards("cards", 10, R.drawable.ic_card),
    Options("options", 11, R.drawable.ic_tune);

    val title get() = when (this) {
        Overview -> tr("Overview")
        Items -> tr("Items")
        Equipment -> tr("Equipment")
        Quests -> tr("Quests")
        Character -> tr("Character")
        Palicoes -> tr("Palicoes")
        Requests -> tr("Requests")
        Collections -> tr("Collections")
        Unlocks -> tr("Unlocks")
        Monsters -> tr("Monsters")
        Cards -> tr("Guild Cards")
        Options -> tr("Options")
    }

    private val summary: String get() = Editor.api.run {
        when (this@Page) {
            Overview, Character -> ""
            Items -> if (itemStore < 2) tr("{} / {} slots used", num(itemUsed), num(itemTotal)) else ""
            Equipment -> equipSummary
            Quests -> questSummary
            Palicoes -> palicoSummary
            Requests -> requestSummary
            Collections -> checksSummary
            Unlocks -> unlockSummary
            Monsters -> monsterSummary
            Cards -> cardsSummary
            Options -> optionsSummary
        }
    }

    /** The line under the title: the start of the summary, what it counts. */
    val sub get() = when (this) {
        Overview, Character -> Editor.api.run { slots.getOrNull(slot)?.takeIf { it.used }?.let { tr("{} · slot {} · HR {}", it.name, slot + 1, it.hr) } ?: "" }
        Cards, Options -> ""
        Requests -> summary
        else -> summary.substringBefore(" · ")
    }

    /** The rest of it, at the top of the page ([PageNote]). */
    val note get() = when (this) {
        Cards, Options -> summary
        else -> summary.substringAfter(" · ", "").replaceFirstChar(Char::uppercase)
    }

    /** Values staged on it. */
    val staged get() = Editor.api.pageCounts.getOrElse(count) { 0 }

    val tabs: List<String> get() = Editor.api.run {
        when (this@Page) {
            Items -> listOf(tr("Item box"), tr("Pouch"), tr("Loadouts"))
            Equipment -> listOf(tr("Hunter"), tr("Palico"), tr("My Sets"), tr("Palico sets"))
            Quests -> questTabs
            Palicoes -> palicoTabs
            Collections -> collectionTabs.zip(collectionCounts) { tab, n -> "$tab $n" }
            Cards -> cardTabs
            Options -> optionTabs
            else -> emptyList()
        }
    }

    /** The tab shown in [api] (0 for a page without tabs). */
    fun tab(api: Api): Int = when (this) {
        Items -> api.itemStore
        Equipment -> api.equipOwner
        Quests -> api.questTab
        Palicoes -> api.palicoTab
        Collections -> api.collectionTab
        Cards -> api.cardTab
        Options -> api.optionTab
        else -> 0
    }

    fun select(tab: Int) = Editor.api.run {
        when (this@Page) {
            Items -> {
                itemStore = tab
                filterItems(itemFilter)
            }
            Equipment -> {
                equipOwner = tab
                val filter = if (tab == 1 && equipFilter == "talisman") "all" else equipFilter
                equipFilter = filter
                filterEquip(filter)
            }
            Quests -> selectQuestTab(tab)
            Palicoes -> selectPalicoTab(tab)
            Collections -> selectCollection(tab)
            Cards -> selectCardTab(tab)
            Options -> selectOptionTab(tab)
            else -> Unit
        }
    }

    companion object {
        /** The navigation bar's; [More] holds the others. */
        val main = listOf(Overview, Items, Equipment, Quests)
        val more = entries - main.toSet()
        fun of(id: String) = entries.firstOrNull { it.id == id } ?: Overview
    }
}

@Composable
fun PageNote(page: Page) = Note(page.note, Modifier.padding(horizontal = Gutter + 4.dp))

/** A tab of a page, a place of the strip a swipe moves along. */
private data class Spot(val page: Page, val tab: Int) {
    val key get() = "${page.id} $tab"
}

/** Opens [page], at [tab] when given. */
fun go(page: Page, tab: Int? = null) {
    if (tab != null) page.select(tab)
    Editor.api.page = page.id
}

/**
 * The page shown, its tabs, and the strip: the four main pages side by side, each with its
 * tabs, so a swipe past a page's last tab goes on to the next page. A page of More is a strip
 * of its own.
 *
 * The editor builds one tab at a time into `Editor.api`. The one a swipe brings in is built
 * into `Editor.side` and shown from there, until the swipe settles and it is the live one.
 */
@Composable
fun Pages(pad: PaddingValues, onTop: @Composable (Page) -> Unit) {
    val page = Page.of(Editor.api.page)
    val group = if (page in Page.main) Page.main else listOf(page)
    val motion = MaterialTheme.motionScheme
    AnimatedContent(
        group,
        transitionSpec = {
            (fadeIn(motion.defaultEffectsSpec()) + scaleIn(motion.defaultSpatialSpec(), 0.94f)) togetherWith fadeOut(motion.fastEffectsSpec())
        },
        label = "page",
    ) { Strip(it, pad, onTop) }
}

@Composable
private fun Strip(group: List<Page>, pad: PaddingValues, onTop: @Composable (Page) -> Unit) {
    val api = Editor.api
    val spots = group.flatMap { p -> List(p.tabs.size.coerceAtLeast(1)) { Spot(p, it) } }
    val livePage = Page.of(api.page)
    val live = spots.indexOf(Spot(livePage, livePage.tab(api)))
    val state = rememberPagerState(live.coerceAtLeast(0)) { spots.size }
    val scope = rememberCoroutineScope()
    // the place just chosen here, until the editor shows it: what it shows meanwhile is old
    var chosen by remember { mutableStateOf<Int?>(null) }
    val places by rememberUpdatedState(spots)
    val shown by rememberUpdatedState(live)
    fun choose(i: Int) {
        chosen = i
        val (p, tab) = places[i]
        if (p.tab(api) != tab) p.select(tab)
        api.page = p.id
    }
    // a swipe that settled
    LaunchedEffect(state) {
        snapshotFlow { state.settledPage }.collect { if (shown >= 0 && it != shown && it != chosen && it < places.size) choose(it) }
    }
    // the editor went elsewhere (a tap on the bar, a field opened from Review)
    LaunchedEffect(live) {
        if (live == chosen) chosen = null
        if (live >= 0 && chosen == null && live != state.settledPage) state.scrollToPage(live)
    }
    // another page or tab starts with everything shown
    val chrome = LocalChrome.current
    LaunchedEffect(live) {
        spots.getOrNull(live)?.let { chrome.live = it.key }
        chrome.show()
    }
    Column(Modifier.fillMaxSize()) {
        val now = spots.getOrNull(state.targetPage.coerceAtMost(spots.lastIndex)) ?: return@Column
        onTop(now.page)
        val tabs = now.page.tabs
        if (tabs.size > 1) {
            PrimaryScrollableTabRow(now.tab, containerColor = pageColor, edgePadding = 8.dp, divider = {}, minTabWidth = 72.dp) {
                tabs.forEachIndexed { i, name ->
                    Tab(i == now.tab, {
                        val to = spots.indexOf(Spot(now.page, i))
                        scope.launch { state.animateScrollToPage(to) }
                    }, text = { Text(name, maxLines = 1) }, unselectedContentColor = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
        // (a tab change drops the quests selected)
        HorizontalPager(state, Modifier.weight(1f), userScrollEnabled = !api.questSelecting, key = { spots.getOrNull(it)?.key ?: it }) { i ->
            val spot = spots.getOrNull(i) ?: return@HorizontalPager
            when {
                i == live -> Content(spot, api, pad)
                else -> {
                    LaunchedEffect(Unit) { Editor.peek(spot.page.id, spot.tab) }
                    val beside = Editor.side
                    if (beside.page == spot.page.id && spot.page.tab(beside) == spot.tab) Content(spot, beside, pad) else Box(Modifier.fillMaxSize())
                }
            }
        }
    }
}

@Composable
private fun Content(spot: Spot, api: Api, pad: PaddingValues) = CompositionLocalProvider(LocalPlace provides spot.key) { when (spot.page) {
    Page.Overview -> OverviewPage(pad)
    Page.Items -> ItemsPage(spot.tab, api, pad)
    Page.Equipment -> EquipmentPage(spot.tab, api, pad)
    Page.Quests -> QuestsPage(spot.tab, api, pad)
    Page.Character -> CharacterPage(pad)
    Page.Palicoes -> PalicoesPage(spot.tab, api, pad)
    Page.Requests -> RequestsPage(pad)
    Page.Collections -> CollectionsPage(spot.tab, api, pad)
    Page.Unlocks -> UnlocksPage(pad)
    Page.Monsters -> MonstersPage(pad)
    Page.Cards -> CardsPage(spot.tab, api, pad)
    Page.Options -> OptionsPage(spot.tab, api, pad)
} }
