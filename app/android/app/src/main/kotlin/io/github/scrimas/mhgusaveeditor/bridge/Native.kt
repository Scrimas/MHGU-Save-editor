package io.github.scrimas.mhgusaveeditor.bridge

/** libmhgu_editor.so (app/gui/src/android/mod.rs). */
internal object Native {
    init {
        System.loadLibrary("mhgu_editor")
    }

    /** Starts the editor's thread, once per process; it calls [host] from then on. */
    @JvmStatic external fun start(host: Host)

    /** Hands the editor's thread a message ([Link]). */
    @JvmStatic external fun send(message: ByteArray)
}
