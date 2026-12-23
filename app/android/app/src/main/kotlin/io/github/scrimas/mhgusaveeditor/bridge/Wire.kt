package io.github.scrimas.mhgusaveeditor.bridge

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import java.io.ByteArrayOutputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.CompletableDeferred

// The bytes between the screens and the editor (app/gui/src/ui/phone.rs says how they go).

/** A picture of the game's, by its number; its pixels came once ([Host.picture]). */
@JvmInline
value class Picture(private val id: Int) {
    val bitmap: ImageBitmap? get() = all[id]

    internal companion object {
        val None = Picture(0)
        val all = ConcurrentHashMap<Int, ImageBitmap>()
    }
}

/** A message from the editor, read in order. */
internal class In(bytes: ByteArray) {
    private val b = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)

    val more: Boolean get() = b.hasRemaining()
    fun short(): Int = b.short.toInt()
    fun int(): Int = b.int
    fun float(): Float = b.float
    fun bool(): Boolean = b.get() != 0.toByte()
    fun color() = Color(b.int)
    fun picture() = Picture(b.int)
    fun string(): String {
        val n = b.int
        val s = String(b.array(), b.position(), n, Charsets.UTF_8)
        b.position(b.position() + n)
        return s
    }

    inline fun <T> list(item: () -> T): List<T> = List(b.int) { item() }
}

/** A message to the editor. */
internal class Out {
    private val o = ByteArrayOutputStream()

    val bytes: ByteArray get() = o.toByteArray()
    fun byte(v: Int) = o.write(v)
    fun short(v: Int) = repeat(2) { o.write(v shr (8 * it)) }
    fun int(v: Int) = repeat(4) { o.write(v shr (8 * it)) }
    fun float(v: Float) = int(v.toRawBits())
    fun bool(v: Boolean) = o.write(if (v) 1 else 0)
    fun string(v: String) {
        val b = v.toByteArray()
        int(b.size)
        o.write(b)
    }

    fun <T> list(v: List<T>, item: (T) -> Unit) {
        int(v.size)
        v.forEach(item)
    }
}

/** How [Api] reaches the editor: everything goes to its thread, in order. */
internal class Link {
    private val waiting = ConcurrentHashMap<Int, CompletableDeferred<In>>()
    private val last = AtomicInteger()

    private inline fun send(kind: Int, write: Out.() -> Unit) = Native.send(Out().apply { byte(kind) }.apply(write).bytes)

    fun set(prop: Int, write: Out.() -> Unit) = send(0) { short(prop); write() }

    fun call(call: Int, write: Out.() -> Unit = {}) = send(1) { short(call); int(0); write() }

    suspend fun ask(call: Int, write: Out.() -> Unit = {}): In {
        val id = last.incrementAndGet()
        val answer = CompletableDeferred<In>()
        waiting[id] = answer
        send(1) { short(call); int(id); write() }
        return answer.await()
    }

    fun answered(id: Int, bytes: ByteArray) {
        waiting.remove(id)?.complete(In(bytes))
    }

    /** Builds tab [tab] of [page] into [Editor.side]. */
    fun peek(page: String, tab: Int) = send(2) { string(page); int(tab) }

    /** A picker's answer: the URIs one per line, "" when cancelled, "!why" without a picker. */
    fun picked(request: Int, uris: String) = send(3) { int(request); string(uris) }

    /** An update's install: PackageInstaller's status (-1 while Android asks the user). */
    fun installed(status: Int, message: String) = send(4) { int(status); string(message) }
}
