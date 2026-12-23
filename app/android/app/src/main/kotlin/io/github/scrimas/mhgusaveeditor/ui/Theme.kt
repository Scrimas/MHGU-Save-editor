package io.github.scrimas.mhgusaveeditor.ui

import android.os.Build
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.snap
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.expressiveLightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.dp
import androidx.core.view.WindowCompat
import io.github.scrimas.mhgusaveeditor.MainActivity
import io.github.scrimas.mhgusaveeditor.bridge.Confidence
import io.github.scrimas.mhgusaveeditor.bridge.Editor

/** The editor's own colours, the same whatever the wallpaper. */
@Immutable
class OwnColors(val confirmed: Color, val derived: Color, val unresolved: Color) {
    fun of(c: Confidence) = when (c) {
        Confidence.Confirmed -> confirmed
        Confidence.Derived -> derived
        Confidence.Unresolved -> unresolved
    }
}

private val LocalOwnColors = staticCompositionLocalOf { OwnColors(Color(0xFF2E7D32), Color(0xFFC49A00), Color(0xFFBA1A1A)) }
val ownColors: OwnColors @Composable @ReadOnlyComposable get() = LocalOwnColors.current

/** The game's icons sit on the game's own dark tile, in light and dark. */
val Tile = Color(0xFF2B2B2B)

/** The page's side margins. */
val Gutter = 16.dp

/** Window widths where the layout changes: a rail beside the page, a detail beside its list. */
val MediumFrom = 600.dp
val ExpandedFrom = 840.dp

@Composable
fun EditorTheme(content: @Composable () -> Unit) {
    val dark = when (Editor.api.forceScheme) {
        "light" -> false
        "dark" -> true
        else -> isSystemInDarkTheme()
    }
    val context = LocalContext.current
    val scheme = when {
        Build.VERSION.SDK_INT >= 31 -> if (dark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        dark -> darkColorScheme()
        else -> expressiveLightColorScheme()
    }
    val view = LocalView.current
    SideEffect {
        // the bars' icons follow the editor's theme, which may not be the system's
        (context as? MainActivity)?.let {
            WindowCompat.getInsetsController(it.window, view).apply {
                isAppearanceLightStatusBars = !dark
                isAppearanceLightNavigationBars = !dark
            }
        }
    }
    val own = if (dark) OwnColors(Color(0xFF7DD98A), Color(0xFFF2CC4D), scheme.error) else OwnColors(Color(0xFF2E7D32), Color(0xFFC49A00), scheme.error)
    CompositionLocalProvider(LocalOwnColors provides own) {
        MaterialExpressiveTheme(scheme, if (Editor.api.animate) MotionScheme.expressive() else Still, content = content)
    }
}

/** Settings, Animations off: what follows a finger still does, the rest jumps. */
private object Still : MotionScheme {
    override fun <T> defaultSpatialSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> fastSpatialSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> slowSpatialSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> defaultEffectsSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> fastEffectsSpec(): FiniteAnimationSpec<T> = snap()
    override fun <T> slowEffectsSpec(): FiniteAnimationSpec<T> = snap()
}

/** Shorthands: the page's background is `page`, its lists sit on it as segmented entries. */
val pageColor: Color @Composable @ReadOnlyComposable get() = MaterialTheme.colorScheme.surfaceContainer
