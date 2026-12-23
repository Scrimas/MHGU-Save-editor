package io.github.scrimas.mhgusaveeditor.bridge

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.graphics.Bitmap
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.OpenableColumns
import android.provider.Settings
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.graphics.asImageBitmap
import io.github.scrimas.mhgusaveeditor.MainActivity
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.nio.ByteBuffer

/**
 * What the editor asks of Android (app/gui/src/android/mod.rs calls these by name, on its own
 * thread). None of them throws: a failure is null (then [lastError]) or "!why".
 */
class Host(private val context: Context) {
    /** The activity on screen, which starts the pickers and pages. */
    internal var activity: MainActivity? = null

    /** The request the picker on screen answers. */
    private var picking = 0
    private val main = Handler(Looper.getMainLooper())
    private val files get() = context.contentResolver

    @Volatile private var lastError = ""

    fun lastError() = lastError

    // --- state ---------------------------------------------------------------------------

    /** What the editor's last piece of work changed, shown at once. */
    fun changed(bytes: ByteArray, side: Boolean) {
        val r = In(bytes)
        val to = if (side) Editor.side else Editor.api
        Snapshot.withMutableSnapshot {
            while (r.more) to.read(r.short(), r)
            if (!side) Editor.ready = true
        }
    }

    fun answered(id: Int, bytes: ByteArray) = Editor.link.answered(id, bytes)

    fun picture(id: Int, width: Int, height: Int, rgba: ByteArray) {
        val b = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        b.copyPixelsFromBuffer(ByteBuffer.wrap(rgba))
        Picture.all[id] = b.asImageBitmap()
    }

    fun strings(bytes: ByteArray) {
        val c = Catalog(In(bytes))
        Snapshot.withMutableSnapshot { catalog = c }
    }

    // --- pickers -------------------------------------------------------------------------

    /** [kind]: 0 a folder, 1 a file, 2 one or more files, 3 a new file named [name]. */
    fun pick(request: Int, kind: Int, mime: String, name: String) {
        val i = when (kind) {
            0 -> Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
            3 -> Intent(Intent.ACTION_CREATE_DOCUMENT).putExtra(Intent.EXTRA_TITLE, name)
            else -> Intent(Intent.ACTION_OPEN_DOCUMENT).putExtra(Intent.EXTRA_ALLOW_MULTIPLE, kind == 2)
        }
        if (kind != 0) i.addCategory(Intent.CATEGORY_OPENABLE).type = mime.ifEmpty { "*/*" }
        i.addFlags(GRANTS or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        main.post {
            picking = request
            try {
                (activity ?: throw IOException("the app is closed")).picker.launch(i)
            } catch (e: Exception) {
                Editor.link.picked(request, why(e))
            }
        }
    }

    /** The picker's answer, null when cancelled. */
    internal fun picked(data: Intent?) {
        val clip = data?.clipData
        val uris = if (clip != null) List(clip.itemCount) { clip.getItemAt(it).uri } else listOfNotNull(data?.data)
        for (u in uris) {
            // kept across runs, so the folder or file opens again next time without a picker
            // (not every provider lets a permission be kept: then it lasts this run)
            runCatching { files.takePersistableUriPermission(u, data!!.flags and GRANTS) }
        }
        Editor.link.picked(picking, uris.joinToString("\n"))
    }

    // --- documents -----------------------------------------------------------------------

    /** "1" while a picked folder or file is still ours (its permission kept). */
    fun canAccess(uri: String): String = answer {
        val u = Uri.parse(uri)
        if (files.persistedUriPermissions.any { it.uri == u && it.isReadPermission && it.isWritePermission }) "1" else "0"
    }

    fun read(uri: String): ByteArray? = try {
        files.openInputStream(Uri.parse(uri))?.use { it.readBytes() } ?: throw IOException("no data")
    } catch (e: Exception) {
        lastError = e.message ?: e.toString()
        null
    }

    /** Replaces the document's bytes; null when written, else why not. */
    fun write(uri: String, data: ByteArray): String? {
        var first: Exception? = null
        // "rwt" truncates in place; some providers only take "wt"
        for (mode in listOf("rwt", "wt")) {
            try {
                (files.openFileDescriptor(Uri.parse(uri), mode) ?: throw IOException("no file")).use { fd ->
                    FileOutputStream(fd.fileDescriptor).use { out ->
                        out.write(data)
                        // (a provider without fsync: the editor reads the file back anyway)
                        runCatching { out.fd.sync() }
                    }
                }
                return null
            } catch (e: Exception) {
                first = first ?: e
            }
        }
        return first!!.message ?: first.toString()
    }

    fun displayName(uri: String): String {
        val u = Uri.parse(uri)
        val name = runCatching {
            files.query(u, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { if (it.moveToFirst()) it.getString(0) else null }
        }.getOrNull()
        return name ?: u.lastPathSegment ?: uri
    }

    /**
     * The save in a picked folder: "place\nsystem's URI\nsystem_backup's URI", then the URIs of
     * MHGU Definitive Edition's files in the order of the editor's modfiles::names (each empty
     * when absent). It is in the folder, its save_0, or save/save_0 (the Recomp's whole files
     * folder picked).
     */
    fun findSave(treeUri: String): String = answer {
        val tree = Uri.parse(treeUri)
        val root = DocumentsContract.getTreeDocumentId(tree)
        for (way in listOf(listOf(), listOf("save_0"), listOf("save", "save_0"))) {
            val folder = way.fold<String, String?>(root) { id, part -> id?.let { child(tree, it, part, true) } } ?: continue
            val system = child(tree, folder, "system", false) ?: continue
            val more = listOf("system_backup") + (1..3).map { "mhgu_de_$it.bin" } + (1..3).flatMap { listOf("mhgu_de_${it}_eq0.bin", "mhgu_de_${it}_eq1.bin") }
            val uris = (listOf(system) + more.map { child(tree, folder, it, false) }).map { id ->
                id?.let { DocumentsContract.buildDocumentUriUsingTree(tree, it).toString() } ?: ""
            }
            return@answer ((listOf(place(tree, root)) + way).joinToString("/") + "\n" + uris.joinToString("\n"))
        }
        "!none"
    }

    /** The folder as the device's storage names it ("Download/MHGU"), else its own name. */
    private fun place(tree: Uri, id: String): String {
        val path = id.substringAfter(':', "")
        if (tree.authority == "com.android.externalstorage.documents" && path.isNotEmpty()) return path
        return displayName(DocumentsContract.buildDocumentUriUsingTree(tree, id).toString())
    }

    private fun child(tree: Uri, parent: String, name: String, folder: Boolean): String? {
        val columns = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE)
        files.query(DocumentsContract.buildChildDocumentsUriUsingTree(tree, parent), columns, null, null, null)?.use { c ->
            while (c.moveToNext()) {
                if (name.equals(c.getString(1), ignoreCase = true) && folder == (c.getString(2) == Document.MIME_TYPE_DIR)) return c.getString(0)
            }
        }
        return null
    }

    // --- updates and links ---------------------------------------------------------------

    /**
     * Hands the APK at [path] (the app's cache, checked against the release's checksums) to
     * Android's package installer, which asks the user and replaces the app: "" then, "?" when
     * the app may not install apps yet (Android's page for that opens).
     */
    fun installApk(path: String): String = answer {
        if (mayInstall("") == "0") return@answer "?"
        val installer = context.packageManager.packageInstaller
        val id = installer.createSession(
            PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply { setAppPackageName(context.packageName) },
        )
        installer.openSession(id).use { session ->
            try {
                val f = File(path)
                session.openWrite("base.apk", 0, f.length()).use { out ->
                    f.inputStream().use { it.copyTo(out) }
                    session.fsync(out)
                }
                val back = Intent(context, InstallReceiver::class.java)
                // mutable: the installer adds its status to it
                val flags = PendingIntent.FLAG_UPDATE_CURRENT or if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
                session.commit(PendingIntent.getBroadcast(context, id, back, flags).intentSender)
            } catch (e: Exception) {
                session.abandon()
                throw e
            }
        }
        ""
    }

    /** "1" when the app may install apps; else "0", and Android's page to allow it opens. */
    fun mayInstall(@Suppress("UNUSED_PARAMETER") unused: String): String {
        if (context.packageManager.canRequestPackageInstalls()) return "1"
        show(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + context.packageName)))
        return "0"
    }

    /** The installer's answer to [installApk]. */
    internal fun installed(intent: Intent) {
        val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
        if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            // Android's own confirmation, which this app has to start
            @Suppress("DEPRECATION") intent.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)?.let(::show)
            Editor.link.installed(-1, "")
        } else {
            Editor.link.installed(status, intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE) ?: "")
        }
    }

    fun openUrl(url: String): String {
        show(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        return ""
    }

    private fun show(i: Intent) {
        main.post {
            try {
                activity?.startActivity(i)
            } catch (e: Exception) {
                lastError = e.toString()
            }
        }
    }

    private inline fun answer(f: () -> String): String = try {
        f()
    } catch (e: Exception) {
        why(e)
    }

    private fun why(e: Exception) = "!" + (e.message ?: e.toString())

    private companion object {
        const val GRANTS = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
    }
}

/**
 * Takes the package installer's answers. Not exported, unlike the activity: the answer holds
 * an intent to start, which must come from the installer and no one else.
 */
class InstallReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = Editor.host.installed(intent)
}
