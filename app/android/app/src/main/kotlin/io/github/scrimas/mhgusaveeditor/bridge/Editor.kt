package io.github.scrimas.mhgusaveeditor.bridge

import android.content.Context
import android.system.Os
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

/**
 * The editor (Rust, one thread of its own) as the screens see it: the state they show and the
 * calls they make. It lives as long as the process, so a new activity finds the save open.
 */
object Editor {
    internal val link = Link()

    /** What is shown, and what every call goes to. */
    val api = Api(link)

    /** The tab a swipe is bringing in ([peek]): its `page` and the page's tab say which. */
    val side = Api(link)

    /** The first state is here. */
    var ready by mutableStateOf(false)
        internal set

    lateinit var host: Host
        private set

    fun start(context: Context) {
        if (::host.isInitialized) return
        host = Host(context.applicationContext)
        // The settings, the snapshots and the working copy of the save live in the app's own
        // folder: the Rust side follows these on Android as on Linux.
        val files = context.filesDir.path
        Os.setenv("HOME", files, true)
        Os.setenv("XDG_CONFIG_HOME", "$files/config", true)
        Os.setenv("XDG_DATA_HOME", "$files/data", true)
        Os.setenv("XDG_CACHE_HOME", "$files/cache", true)
        Native.start(host)
    }

    fun peek(page: String, tab: Int) = link.peek(page, tab)
}
