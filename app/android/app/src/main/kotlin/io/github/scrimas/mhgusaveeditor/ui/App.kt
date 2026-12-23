package io.github.scrimas.mhgusaveeditor.ui

import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animate
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.windowInsetsTopHeight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.FloatingActionButtonDefaults
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MediumFlexibleTopAppBar
import androidx.compose.material3.ShortNavigationBar
import androidx.compose.material3.ShortNavigationBarItem
import androidx.compose.material3.SmallExtendedFloatingActionButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.WideNavigationRail
import androidx.compose.material3.WideNavigationRailItem
import androidx.compose.material3.WideNavigationRailValue
import androidx.compose.material3.rememberWideNavigationRailState
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.num
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.pages.CharactersSheet
import io.github.scrimas.mhgusaveeditor.ui.pages.FillSheet
import io.github.scrimas.mhgusaveeditor.ui.pages.OpenScreen
import io.github.scrimas.mhgusaveeditor.ui.pages.QuestSelectionBar
import io.github.scrimas.mhgusaveeditor.ui.pages.SnapshotsSheet
import io.github.scrimas.mhgusaveeditor.ui.pages.UpdateSheets
import io.github.scrimas.mhgusaveeditor.ui.pages.openAbout
import io.github.scrimas.mhgusaveeditor.ui.pages.openSettings
import kotlin.math.roundToInt
import kotlinx.coroutines.launch

@Composable
fun App() {
    val api = Editor.api
    val activity = LocalActivity.current
    val settling = MaterialTheme.motionScheme.defaultEffectsSpec<Float>()
    val chrome = with(LocalDensity.current) { remember(density) { Chrome(TopAppBarDefaults.TopAppBarExpandedHeight.toPx(), settling) } }
    CompositionLocalProvider(LocalChrome provides chrome) { Surface(Modifier.fillMaxSize(), color = pageColor) {
        if (api.loaded) Home() else OpenScreen()
        ReviewSheet()
        WriteScreen()
        SnapshotsSheet()
        FillSheet()
        CharactersSheet()
        Overlays()
        UpdateSheets()
        Ask(
            api.openAsk.isNotEmpty(), { api.openAsk = "" }, tr("Open another save?"),
            tr("The changes in Review are not in the save yet. Opening another save drops them."), tr("Open"), api::openConfirmed,
        )
        Ask(
            api.quitOpen, { api.quitOpen = false }, tr("Leave without writing?"),
            tr("The changes in Review are not in the save yet. Leaving drops them."), tr("Leave"),
        ) {
            api.undoAll()
            activity?.finish()
        }
        Snacks()
    } }
}

/** A save is open: the pages, with the bar under them on a phone, the rail beside them in a wider window. */
@Composable
private fun Home() {
    val api = Editor.api
    val chrome = LocalChrome.current
    val page = Page.of(api.page)
    // leaving asks first while changes are not written; with none, Back is Android's own
    BackHandler(api.changeCount > 0) { api.quitOpen = true }
    BackPreview(page != Page.Overview, { api.page = Page.Overview.id }) {
        BoxWithConstraints(Modifier.fillMaxSize()) {
            val height = maxHeight
            if (maxWidth < MediumFrom) {
                Column {
                    Box(Modifier.weight(1f)) {
                        Body(height)
                        // (with the navigation bar away, over the gesture bar)
                        val gestures = WindowInsets.navigationBars.getBottom(LocalDensity.current)
                        ReviewButton(Modifier.align(Alignment.BottomEnd).offset { IntOffset(0, -(gestures * chrome.away).roundToInt()) }.padding(16.dp), page)
                    }
                    if (page == Page.Quests && api.questSelecting) QuestSelectionBar() else Box(Modifier.slidesDown(chrome)) { Bar(page) }
                }
            } else {
                Row {
                    Rail(page, height)
                    Column(Modifier.weight(1f)) {
                        Box(Modifier.weight(1f)) { Body(height) }
                        if (page == Page.Quests && api.questSelecting) QuestSelectionBar()
                    }
                }
            }
        }
    }
}

@Composable
private fun Body(height: Dp) {
    val api = Editor.api
    val chrome = LocalChrome.current
    val sides = WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal)
    // a phone on its side has no height to give: a small bar, and no large title to fold (which
    // would keep the scroll for itself)
    val low = height < 480.dp
    val behavior = TopAppBarDefaults.exitUntilCollapsedScrollBehavior(canScroll = { !low })
    // room under the lists for the Review button
    val pad = PaddingValues(top = 12.dp, bottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding() + if (api.changeCount > 0) 96.dp else 24.dp)
    SideEffect { chrome.titleOpen = { !low && behavior.state.collapsedFraction < 1f } }
    // another page starts with its large title
    val settling = MaterialTheme.motionScheme.defaultEffectsSpec<Float>()
    LaunchedEffect(api.page) { animate(behavior.state.heightOffset, 0f, animationSpec = settling) { v, _ -> behavior.state.heightOffset = v } }
    Box(Modifier.windowInsetsPadding(sides).imePadding().nestedScroll(behavior.nestedScrollConnection).nestedScroll(chrome)) {
        Pages(pad) { page ->
            val selecting = page == Page.Quests && api.questSelecting
            val title = @Composable { Text(if (selecting) tr("{} selected", num(api.questSelected)) else page.title, maxLines = 1, overflow = TextOverflow.Ellipsis) }
            // (Items keeps the line's room on the tab that has none, so its tabs don't jump)
            val sub: (@Composable () -> Unit)? = if (page.sub.isEmpty() && page != Page.Items) null else ({ Text(page.sub, maxLines = 1, overflow = TextOverflow.Ellipsis) })
            val colors = TopAppBarDefaults.topAppBarColors(pageColor, pageColor)
            // (the bar keeps its height: the quests don't move under the finger that starts selecting them)
            val leave = @Composable { if (selecting) GlyphButton(R.drawable.ic_close, tr("Close")) { api.questSelectNone() } }
            val actions = @Composable {
                if (!selecting) {
                    val more = page.actions()
                    if (more.isNotEmpty()) GlyphButton(R.drawable.ic_more_vert, tr("More options")) { actions(page.title, more) }
                    SlotAvatar { openSlots() }
                }
            }
            val none = WindowInsets(0)
            Spacer(Modifier.windowInsetsTopHeight(WindowInsets.safeDrawing))
            Box(Modifier.slidesUp(chrome)) {
                if (low) TopAppBar(title, sub ?: {}, navigationIcon = leave, actions = { actions() }, windowInsets = none, colors = colors)
                else MediumFlexibleTopAppBar(title, subtitle = sub, navigationIcon = leave, actions = { actions() }, windowInsets = none, colors = colors, scrollBehavior = behavior)
            }
        }
    }
}

/** What the page's ⋮ offers. */
private fun Page.actions(): List<Action> = Editor.api.run {
    val csv = { export: () -> Unit, import: () -> Unit ->
        listOf(
            Action(R.drawable.ic_upload, tr("Export box to CSV…"), run = export),
            Action(R.drawable.ic_download, tr("Import box from CSV…"), run = import),
        )
    }
    when {
        this@actions == Page.Items && itemStore == 0 -> csv(::itemExport, ::itemImport) + Action(R.drawable.ic_delete, tr("Empty box…")) { preview("items:empty") }
        this@actions == Page.Items && itemStore == 1 -> listOf(Action(R.drawable.ic_delete, tr("Empty pouch…")) { preview("items:empty") })
        this@actions == Page.Equipment && equipOwner < 2 -> csv(::equipExport, ::equipImport)
        else -> emptyList()
    }
}

/** The character every page shows. */
@Composable
private fun SlotAvatar(onClick: () -> Unit) {
    val api = Editor.api
    val slot = api.slots.getOrNull(api.slot)
    IconButton(onClick) {
        Box(Modifier.size(36.dp).clip(MaterialShapes.Cookie9Sided.toShape())) {
            Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.tertiaryContainer) {
                Box(contentAlignment = Alignment.Center) { Text(slot?.initial ?: "", style = MaterialTheme.typography.titleMediumEmphasized) }
            }
        }
    }
}

@Composable
private fun Staged(n: Int, content: @Composable () -> Unit) =
    BadgedBox({ if (n > 0) Badge(containerColor = MaterialTheme.colorScheme.tertiary) { Text(num(n)) } }) { content() }

@Composable
private fun Bar(page: Page) {
    ShortNavigationBar {
        Page.main.forEach { p ->
            ShortNavigationBarItem(p == page, { go(p) }, { Staged(p.staged) { Glyph(if (p == page) p.iconOn else p.icon) } }, { Text(p.title, maxLines = 1) })
        }
        ShortNavigationBarItem(page in Page.more, { openMore() }, { Staged(Page.more.sumOf { it.staged }) { Glyph(R.drawable.ic_more) } }, { Text(tr("More"), maxLines = 1) })
    }
}

/** The rail of a wide window; opened, it lists every page and the app's own screens. */
@Composable
private fun Rail(page: Page, height: Dp) {
    val api = Editor.api
    val state = rememberWideNavigationRailState()
    val scope = rememberCoroutineScope()
    val open = state.targetValue == WideNavigationRailValue.Expanded
    WideNavigationRail(
        Modifier.fillMaxHeight(),
        state,
        header = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                GlyphButton(R.drawable.ic_menu, if (open) tr("Close the menu") else tr("Open the menu"), Modifier.padding(start = 24.dp)) { scope.launch { state.toggle() } }
                AnimatedVisibility(api.changeCount > 0) {
                    SmallExtendedFloatingActionButton(
                        { Text(tr("Review")) }, { Staged(api.changeCount) { Glyph(R.drawable.ic_review, tr("Review")) } }, { api.reviewOpen = true },
                        Modifier.padding(start = 20.dp), expanded = open, elevation = FloatingActionButtonDefaults.loweredElevation(),
                    )
                }
            }
        },
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), Arrangement.spacedBy(if (open) 0.dp else 12.dp)) {
            @Composable
            fun item(title: String, icon: Int, on: Boolean = false, staged: Int = 0, onClick: () -> Unit) =
                WideNavigationRailItem(on, onClick, { Staged(staged) { Glyph(icon) } }, { Text(title, maxLines = 1) }, open)
            // (closed, a low window has room for the main pages only)
            val pages = if (open || height > 900.dp) Page.entries else Page.main + listOfNotNull(page.takeIf { it in Page.more })
            pages.forEach { p -> item(p.title, if (p == page) p.iconOn else p.icon, p == page, p.staged) { go(p) } }
            if (!open) item(tr("More"), R.drawable.ic_more, staged = (Page.more - pages.toSet()).sumOf { it.staged }) { openMore() }
            if (open) appScreens().forEach { a -> item(a.title, a.icon, onClick = a.run) }
        }
    }
}

/** The changes waiting in Review; not over the quests being selected, whose bar is there. */
@Composable
private fun ReviewButton(modifier: Modifier, page: Page) {
    val api = Editor.api
    val motion = MaterialTheme.motionScheme
    AnimatedVisibility(api.changeCount > 0 && !(page == Page.Quests && api.questSelecting), modifier, scaleIn(motion.fastSpatialSpec()), scaleOut(motion.fastSpatialSpec())) {
        ExtendedFloatingActionButton(
            { Text(tr("Review · {}", num(api.changeCount))) },
            { Glyph(R.drawable.ic_review, tr("Review")) },
            { api.reviewOpen = true },
            expanded = !LocalChrome.current.small,
            containerColor = MaterialTheme.colorScheme.primaryContainer,
        )
    }
}

/** The app's screens that are no page of the save. */
private fun appScreens() = listOf(
    Action(R.drawable.ic_snapshot, tr("Snapshots")) {
        Editor.api.listSnapshots()
        Editor.api.snapshotsOpen = true
    },
    Action(R.drawable.ic_folder, tr("Open save…")) { over { OpenScreen(this) } },
    Action(R.drawable.ic_settings, tr("Settings")) { openSettings() },
    Action(R.drawable.ic_about, tr("About")) { openAbout() },
)

/** More: the pages the bar has no room for, then the app's screens. */
private fun openMore() = over {
    Sheet {
        val page = Page.of(Editor.api.page)
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = Gutter).padding(bottom = 24.dp), Arrangement.spacedBy(16.dp)) {
            BoxWithConstraints {
                val columns = if (maxWidth > 480.dp) 4 else 3
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Page.more.chunked(columns).forEach { row ->
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            row.forEach { p ->
                                val on = p == page
                                Surface(
                                    {
                                        close()
                                        go(p)
                                    },
                                    Modifier.weight(1f),
                                    shape = MaterialTheme.shapes.largeIncreased,
                                    color = if (on) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceBright,
                                ) {
                                    Column(Modifier.padding(4.dp, 16.dp), Arrangement.spacedBy(8.dp), Alignment.CenterHorizontally) {
                                        Staged(p.staged) { Glyph(p.icon) }
                                        Text(p.title, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge)
                                    }
                                }
                            }
                            repeat(columns - row.size) { Box(Modifier.weight(1f)) }
                        }
                    }
                }
            }
            val screens = appScreens()
            Entries(screens.size) { i ->
                Entry(screens[i].title, index = i, count = screens.size, leading = { Glyph(screens[i].icon) }) {
                    close()
                    screens[i].run()
                }
            }
        }
    }
}

/** The save's three character slots: every page shows the one picked. */
private fun openSlots() = over {
    val api = Editor.api
    Sheet(tr("Character"), tr("Every page shows the character picked here.")) {
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = Gutter).padding(bottom = 24.dp), Arrangement.spacedBy(16.dp)) {
            Entries(api.slots.size) { i ->
                val s = api.slots[i]
                val on = i == api.slot
                Entry(
                    if (s.used) s.name else tr("Slot {} · empty", i + 1), index = i, count = api.slots.size, selected = on, enabled = s.used,
                    sub = if (s.used) tr("Slot {} · HR {} · {}", i + 1, s.hr, s.playtime) else "",
                    leading = {
                        Box(Modifier.size(44.dp).clip((if (on) MaterialShapes.Cookie9Sided else MaterialShapes.Circle).toShape())) {
                            Surface(Modifier.fillMaxSize(), color = if (s.used) MaterialTheme.colorScheme.tertiaryContainer else MaterialTheme.colorScheme.surfaceContainerHighest) {
                                Box(contentAlignment = Alignment.Center) { Text(if (s.used) s.initial else "${i + 1}", style = MaterialTheme.typography.titleMediumEmphasized) }
                            }
                        }
                    },
                    trailing = if (on) ({ Glyph(R.drawable.ic_check, tr("Shown")) }) else null,
                ) {
                    api.selectSlot(i)
                    close()
                }
            }
            Entry(tr("Characters…"), leading = { Glyph(R.drawable.ic_person) }, sub = tr("Copy, swap, delete, export or import a whole character")) {
                close()
                api.charactersOpen = true
            }
        }
    }
}
