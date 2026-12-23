package io.github.scrimas.mhgusaveeditor.ui.pages

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.drag
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.bridge.tr
import io.github.scrimas.mhgusaveeditor.ui.Glyph
import io.github.scrimas.mhgusaveeditor.ui.Sheet
import io.github.scrimas.mhgusaveeditor.ui.over
import kotlin.math.roundToInt
import kotlinx.coroutines.launch

/** Twelve hues in three shades, then greys: a row each. */
private val presets = listOf(
    listOf(0xF22424, 0xF28B24, 0xF2D024, 0x8BF224, 0x24F269, 0x24F2F2, 0x249CF2, 0x2447F2, 0x7A24F2, 0xF224F2, 0xF2248B, 0xF22435),
    listOf(0xBF3939, 0xBF7C39, 0xBFA939, 0x7CBF39, 0x39BF66, 0x39BFBF, 0x3987BF, 0x3950BF, 0x7139BF, 0xBF39BF, 0xBF397C, 0xBF3945),
    listOf(0x803333, 0x805933, 0x807333, 0x598033, 0x33804D, 0x338080, 0x336080, 0x334080, 0x533380, 0x803380, 0x803359, 0x803339),
    listOf(0xFFFFFF, 0xE0E0E0, 0xBFBFBF, 0x9E9E9E, 0x808080, 0x666666, 0x525252, 0x404040, 0x2E2E2E, 0x1F1F1F, 0x121212, 0x000000),
).map { row -> row.map { Color(0xFF000000 or it.toLong()) } }

private fun hex(c: Color) = "#%06X".format(c.toArgb() and 0xFFFFFF)

/** Black or white, whichever reads on [c]. */
private fun inkOn(c: Color) = if (c.luminance() > 0.35f) Color.Black else Color.White

/** A colour as hue (0 to 360), saturation and brightness (0 to 1), which the sliders move. */
private class Hsv(c: Color) {
    var h by mutableFloatStateOf(0f)
    var s by mutableFloatStateOf(0f)
    var v by mutableFloatStateOf(0f)
    val color get() = Color.hsv(h, s, v)

    init {
        set(c)
    }

    fun set(c: Color) {
        val to = FloatArray(3).also { android.graphics.Color.colorToHSV(c.toArgb(), it) }
        // a grey has no hue: the slider stays where it was
        if (to[1] > 0) h = to[0]
        s = to[1]
        v = to[2]
    }
}

/** The colour sheet: [onPick] gets "#RRGGBB" when the colour is applied. */
fun pickColour(title: String, colour: Color, onPick: (String) -> Unit) = over {
    Sheet(title) {
        val api = Editor.api
        val focus = LocalFocusManager.current
        val hsv = remember { Hsv(colour) }
        val now = hsv.color
        fun set(c: Color) {
            focus.clearFocus()
            hsv.set(c)
        }
        Column(Modifier.weight(1f, false).verticalScroll(rememberScrollState()).padding(horizontal = 24.dp), Arrangement.spacedBy(16.dp)) {
            Row(Modifier.fillMaxWidth().height(64.dp).clip(MaterialTheme.shapes.large)) {
                Half(colour, Modifier.weight(1f).clickable(onClickLabel = tr("Undo")) { set(colour) })
                Half(now, Modifier.weight(1f))
            }
            Field(hsv) { focus.clearFocus() }
            Hue(hsv) { focus.clearFocus() }
            HexField(hex(now)) { hsv.set(it) }
            if (api.recentColours.isNotEmpty()) {
                Row(Modifier.horizontalScroll(rememberScrollState())) {
                    api.recentColours.forEach { c -> SwatchButton(c, hex(c), hex(c) == hex(now)) { set(c) } }
                }
            }
            Column(Modifier.horizontalScroll(rememberScrollState())) {
                presets.forEach { row -> Row { row.forEach { c -> SwatchButton(c, hex(c), hex(c) == hex(now)) { set(c) } } } }
            }
        }
        Row(Modifier.fillMaxWidth().padding(24.dp, 16.dp), Arrangement.spacedBy(8.dp, Alignment.End)) {
            TextButton(::close, ButtonDefaults.shapes()) { Text(tr("Cancel")) }
            Button(
                {
                    close()
                    api.colourUsed(hex(now))
                    onPick(hex(now))
                },
                ButtonDefaults.shapes(),
            ) { Text(tr("Apply")) }
        }
    }
}

@Composable
private fun Half(c: Color, modifier: Modifier) =
    Box(modifier.fillMaxHeight().background(c), Alignment.Center) { Text(hex(c), color = inkOn(c), style = MaterialTheme.typography.titleSmallEmphasized) }

/** Saturation across, brightness up: the point follows the finger. */
@Composable
private fun Field(hsv: Hsv, onTouch: () -> Unit) {
    var held by remember { mutableStateOf(false) }
    val radius by animateDpAsState(if (held) 18.dp else 12.dp, MaterialTheme.motionScheme.fastSpatialSpec(), label = "point")
    Box(Modifier.fillMaxWidth().height(200.dp)) {
        Box(
            Modifier.fillMaxSize().clip(MaterialTheme.shapes.large)
                .drawBehind {
                    drawRect(Brush.horizontalGradient(listOf(Color.White, Color.hsv(hsv.h, 1f, 1f))))
                    drawRect(Brush.verticalGradient(listOf(Color.Transparent, Color.Black)))
                }
                .pointerInput(hsv) {
                    fun to(at: Offset) {
                        hsv.s = (at.x / size.width).coerceIn(0f, 1f)
                        hsv.v = 1 - (at.y / size.height).coerceIn(0f, 1f)
                    }
                    awaitEachGesture {
                        val down = awaitFirstDown()
                        // the sheet and its scroll leave this finger alone
                        down.consume()
                        onTouch()
                        held = true
                        to(down.position)
                        drag(down.id) {
                            it.consume()
                            to(it.position)
                        }
                        held = false
                    }
                },
        )
        Box(
            Modifier.fillMaxSize().drawBehind {
                val at = Offset(hsv.s * size.width, (1 - hsv.v) * size.height)
                drawCircle(Color.Black.copy(alpha = 0.3f), radius.toPx() + 1.dp.toPx(), at)
                drawCircle(Color.White, radius.toPx(), at)
                drawCircle(hsv.color, radius.toPx() - 3.dp.toPx(), at)
            },
        )
        // a screen reader gets the two values as sliders of their own
        Row(Modifier.fillMaxSize()) {
            Box(Modifier.weight(1f).fillMaxHeight().percent(tr("Saturation"), hsv.s) { hsv.s = it })
            Box(Modifier.weight(1f).fillMaxHeight().percent(tr("Brightness"), hsv.v) { hsv.v = it })
        }
    }
}

private fun Modifier.percent(label: String, value: Float, onChange: (Float) -> Unit) = semantics {
    contentDescription = label
    progressBarRangeInfo = ProgressBarRangeInfo(value, 0f..1f)
    setProgress {
        onChange(it.coerceIn(0f, 1f))
        true
    }
}

@Composable
private fun Hue(hsv: Hsv, onTouch: () -> Unit) {
    val label = tr("Hue")
    val state = remember { SliderState(hsv.h, trackRange = 0f..360f) }
    state.value = hsv.h
    Slider(
        state,
        {
            onTouch()
            hsv.h = it
        },
        Modifier.semantics {
            contentDescription = label
            stateDescription = "${hsv.h.roundToInt()}°"
        },
        thumb = {
            Box(Modifier.size(32.dp).background(Color.White, CircleShape).border(1.dp, MaterialTheme.colorScheme.outline, CircleShape).padding(4.dp).background(Color.hsv(hsv.h, 1f, 1f), CircleShape))
        },
        track = {
            Box(Modifier.fillMaxWidth().height(24.dp).clip(CircleShape).drawBehind { drawRect(Brush.horizontalGradient(List(13) { Color.hsv(it * 30f, 1f, 1f) })) })
        },
    )
}

/** The colour typed as #RRGGBB: taken as soon as it is one. */
@Composable
private fun HexField(text: String, onColour: (Color) -> Unit) {
    var own by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    val focus = LocalFocusManager.current
    OutlinedTextField(
        own ?: text,
        { typed ->
            own = typed.take(7)
            scope.launch { Editor.api.parseColour(typed).let { if (it.alpha > 0) onColour(it) } }
        },
        Modifier.fillMaxWidth().onFocusChanged { own = if (it.isFocused) own ?: text else null },
        label = { Text("#RRGGBB") },
        singleLine = true,
        keyboardOptions = KeyboardOptions(KeyboardCapitalization.Characters, autoCorrectEnabled = false, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions { focus.clearFocus() },
    )
}

/** A colour to pick; the one in use is a flower with a check. */
@Composable
internal fun SwatchButton(color: Color, label: String, on: Boolean, onClick: () -> Unit) {
    val grow by animateFloatAsState(if (on) 1f else 0.82f, MaterialTheme.motionScheme.fastSpatialSpec(), label = "swatch")
    val edge by animateColorAsState(if (on) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.outlineVariant, MaterialTheme.motionScheme.fastEffectsSpec(), "edge")
    val shape = if (on) MaterialShapes.Cookie9Sided.toShape() else CircleShape
    Box(
        Modifier.size(48.dp).clip(CircleShape).clickable(role = Role.RadioButton, onClick = onClick).semantics {
            contentDescription = label
            selected = on
        },
        Alignment.Center,
    ) {
        Box(Modifier.size(44.dp * grow).clip(shape).background(color).border(if (on) 2.dp else 1.dp, edge, shape), Alignment.Center) {
            if (on) Glyph(R.drawable.ic_check, modifier = Modifier.size(20.dp), tint = inkOn(color))
        }
    }
}
