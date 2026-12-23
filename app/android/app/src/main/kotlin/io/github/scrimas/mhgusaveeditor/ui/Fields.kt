package io.github.scrimas.mhgusaveeditor.ui

import androidx.annotation.DrawableRes
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.ButtonGroupDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.material3.ToggleButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.github.scrimas.mhgusaveeditor.R
import io.github.scrimas.mhgusaveeditor.bridge.num
import io.github.scrimas.mhgusaveeditor.bridge.tr
import kotlinx.coroutines.delay

/** The search of a list. [text] is the editor's; what is typed goes to [onChange] at once. */
@Composable
fun SearchField(text: String, hint: String, modifier: Modifier = Modifier, onChange: (String) -> Unit) {
    // the field keeps its own text: the editor's comes back a moment later
    var own by remember { mutableStateOf(text) }
    var focused by remember { mutableStateOf(false) }
    LaunchedEffect(text) { if (!focused) own = text }
    val focus = LocalFocusManager.current
    fun put(s: String) {
        own = s
        onChange(s)
    }
    TextField(
        own,
        ::put,
        modifier.fillMaxWidth().onFocusChanged { focused = it.isFocused },
        placeholder = { Text(hint, maxLines = 1) },
        leadingIcon = { Glyph(R.drawable.ic_search) },
        trailingIcon = if (own.isEmpty()) null else ({ GlyphButton(R.drawable.ic_close, tr("Clear")) { put("") } }),
        singleLine = true,
        shape = CircleShape,
        colors = TextFieldDefaults.colors(
            focusedContainerColor = MaterialTheme.colorScheme.surfaceContainerHighest,
            unfocusedContainerColor = MaterialTheme.colorScheme.surfaceContainerHighest,
            focusedIndicatorColor = Color.Transparent,
            unfocusedIndicatorColor = Color.Transparent,
        ),
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
        keyboardActions = KeyboardActions { focus.clearFocus() },
    )
}

/** Filters of a list, side by side; they scroll when they don't fit. */
@Composable
fun Chips(modifier: Modifier = Modifier, content: @Composable () -> Unit) =
    Row(modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = Gutter), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) { content() }

@Composable
fun Chip(text: String, on: Boolean, @DrawableRes icon: Int? = null, onClick: () -> Unit) = FilterChip(
    on, onClick, { Text(text) },
    leadingIcon = (if (on) R.drawable.ic_check else icon)?.let { { Glyph(it, modifier = Modifier.size(18.dp)) } },
)

/** One of a few short choices, as connected buttons. */
@Composable
fun Segments(options: List<String>, value: Int, modifier: Modifier = Modifier, onPick: (Int) -> Unit) {
    Row(modifier.fillMaxWidth(), Arrangement.spacedBy(ButtonGroupDefaults.ConnectedSpaceBetween)) {
        options.forEachIndexed { i, o ->
            ToggleButton(
                i == value,
                { onPick(i) },
                Modifier.weight(1f).semantics { role = Role.RadioButton },
                shapes = when (i) {
                    0 -> ButtonGroupDefaults.connectedLeadingButtonShapes()
                    options.lastIndex -> ButtonGroupDefaults.connectedTrailingButtonShapes()
                    else -> ButtonGroupDefaults.connectedMiddleButtonShapes()
                },
            ) { Text(o, maxLines = 1) }
        }
    }
}

/** An entry that opens the list of its choices ([choose]). */
@Composable
fun ChoiceEntry(
    label: String, options: List<String>, value: Int, modifier: Modifier = Modifier, index: Int = 0, count: Int = 1,
    was: String = "", warning: String = "", key: String = "", enabled: Boolean = true, sub: String = "", onPick: (Int) -> Unit,
) = Entry(
    options.getOrElse(value) { "—" }, modifier, index, count, sub = sub, overline = label, was = was, warning = warning, key = key, enabled = enabled,
    trailing = { Glyph(R.drawable.ic_chevron_down) },
) { choose(label, options, value, onPick) }

@Composable
fun SwitchEntry(
    title: String, on: Boolean, modifier: Modifier = Modifier, index: Int = 0, count: Int = 1, sub: String = "",
    was: String = "", key: String = "", changed: Boolean = was.isNotEmpty(), enabled: Boolean = true, leading: (@Composable () -> Unit)? = null, onToggle: (Boolean) -> Unit,
) = Entry(
    title, modifier.semantics { role = Role.Switch }, index, count, sub = sub, was = was, key = key, changed = changed, enabled = enabled, leading = leading,
    trailing = {
        Switch(on, null, enabled = enabled, thumbContent = if (on) ({ Glyph(R.drawable.ic_check, modifier = Modifier.size(16.dp)) }) else null)
    },
) { onToggle(!on) }

@Composable
fun CheckEntry(
    title: String, on: Boolean, modifier: Modifier = Modifier, index: Int = 0, count: Int = 1, sub: String = "",
    was: String = "", key: String = "", changed: Boolean = was.isNotEmpty(), enabled: Boolean = true, leading: (@Composable () -> Unit)? = null, onToggle: (Boolean) -> Unit,
) = Entry(
    title, modifier.semantics { role = Role.Checkbox }, index, count, sub = sub, was = was, key = key, changed = changed, enabled = enabled, leading = leading,
    trailing = { Checkbox(on, null, enabled = enabled) },
) { onToggle(!on) }

/**
 * A text of the save, given to [onCommit] when the keyboard's Done is pressed or the field is
 * left. [limit]: the most characters it takes.
 */
@Composable
fun TextEntry(label: String, text: String, modifier: Modifier = Modifier, limit: Int = Int.MAX_VALUE, lines: Int = 1, onCommit: (String) -> Unit) {
    var own by remember(text) { mutableStateOf(text) }
    val now by rememberUpdatedState(text)
    var sent by remember { mutableIntStateOf(0) }
    val focus = LocalFocusManager.current
    // a text the editor refused goes back to the one it keeps
    LaunchedEffect(sent) {
        delay(500)
        if (sent > 0) own = now
    }
    OutlinedTextField(
        own,
        { if (it.length <= limit) own = it },
        modifier.fillMaxWidth().onFocusChanged {
            if (!it.isFocused && own != text) {
                onCommit(own)
                sent++
            }
        },
        label = { Text(label) },
        singleLine = lines == 1,
        maxLines = lines,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions { focus.clearFocus() },
    )
}

/**
 * A number between − and +, which step by one and keep stepping while held; a tap on the
 * number types it. Every step and every typed number (Done, or the field left) goes to
 * [onChange]. [limit] is where the game stops, when lower than [max]: a button takes the
 * number there (0: no button).
 */
@Composable
fun NumberField(value: Int, max: Int, modifier: Modifier = Modifier, min: Int = 0, limit: Int = max, label: String = "", enabled: Boolean = true, onChange: (Int) -> Unit) {
    val now by rememberUpdatedState(value)
    val haptic = LocalHapticFeedback.current
    fun step(by: Int) {
        val to = (now + by).coerceIn(min, max)
        if (to != now) {
            haptic.performHapticFeedback(HapticFeedbackType.SegmentTick)
            onChange(to)
        }
    }
    Row(modifier, Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
        StepButton(R.drawable.ic_minus, tr("Less"), enabled && value > min) { step(-1) }
        NumberInput(value, min, max, label, enabled, onChange)
        StepButton(R.drawable.ic_add, tr("More"), enabled && value < max) { step(1) }
        if (limit in (min + 1)..<max || limit == max && max < 100_000) {
            FilledTonalIconButton({ onChange(limit) }, IconButtonDefaults.shapes(), enabled = enabled && value != limit) { Glyph(R.drawable.ic_max, tr("Maximum, {}", num(limit))) }
        }
    }
}

@Composable
private fun StepButton(@DrawableRes icon: Int, label: String, enabled: Boolean, onStep: () -> Unit) {
    val source = remember { MutableInteractionSource() }
    val held by source.collectIsPressedAsState()
    val step by rememberUpdatedState(onStep)
    LaunchedEffect(held) {
        if (!held) return@LaunchedEffect
        delay(400)
        var wait = 120L
        while (true) {
            step()
            delay(wait)
            wait = (wait - 6).coerceAtLeast(20)
        }
    }
    FilledTonalIconButton(onStep, IconButtonDefaults.shapes(), enabled = enabled, interactionSource = source) { Glyph(icon, label) }
}

@Composable
private fun NumberInput(value: Int, min: Int, max: Int, label: String, enabled: Boolean, onChange: (Int) -> Unit) {
    var focused by remember { mutableStateOf(false) }
    var own by remember { mutableStateOf(TextFieldValue()) }
    val focus = LocalFocusManager.current
    val colors = MaterialTheme.colorScheme
    // what is typed replaces the number: all of it selected, once the tap has put its cursor
    LaunchedEffect(focused) {
        withFrameNanos { }
        own = own.copy(selection = TextRange(0, own.text.length))
    }
    Box(
        Modifier.width((36 + 11 * num(max).length).dp).clip(MaterialTheme.shapes.medium)
            .background(if (focused) colors.surfaceContainerHighest else Color.Transparent)
            .border(1.dp, if (focused) colors.primary else colors.outlineVariant, MaterialTheme.shapes.medium)
            .padding(horizontal = 6.dp, vertical = 11.dp),
        Alignment.Center,
    ) {
        BasicTextField(
            if (focused) own else TextFieldValue(num(value)),
            { v -> own = v.copy(text = v.text.filter { it.isDigit() || it == '-' && min < 0 }.take(9)) },
            Modifier.fillMaxWidth().semantics { if (label.isNotEmpty()) contentDescription = label }.onFocusChanged {
                if (it.isFocused && !focused) own = TextFieldValue(value.toString())
                if (!it.isFocused && focused) own.text.toIntOrNull()?.coerceIn(min, max)?.let { n -> if (n != value) onChange(n) }
                focused = it.isFocused
            },
            enabled = enabled,
            textStyle = MaterialTheme.typography.titleMedium.copy(color = if (enabled) colors.onSurface else colors.onSurface.copy(alpha = 0.38f), textAlign = TextAlign.Center),
            singleLine = true,
            cursorBrush = SolidColor(colors.primary),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number, imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions { focus.clearFocus() },
        )
    }
}

/** [NumberField] as an entry of a list, its label over it. */
@Composable
fun NumberEntry(
    label: String, value: Int, max: Int, modifier: Modifier = Modifier, index: Int = 0, count: Int = 1, min: Int = 0, limit: Int = max,
    sub: String = "", was: String = "", warning: String = "", key: String = "", onChange: (Int) -> Unit,
) = Block(modifier, index, count, key) {
    Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.CenterVertically) {
        Text(label, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
        if (was.isNotEmpty()) ChangedDot()
    }
    Note(sub)
    NumberField(value, max, min = min, limit = limit, label = label, onChange = onChange)
    Warning(warning)
    Was(was, key)
}

/** A colour's swatch. */
@Composable
fun Swatch(color: Color, modifier: Modifier = Modifier, selected: Boolean = false) = Surface(
    modifier.size(36.dp), CircleShape, color,
    border = androidx.compose.foundation.BorderStroke(if (selected) 3.dp else 1.dp, if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outlineVariant),
) {}
