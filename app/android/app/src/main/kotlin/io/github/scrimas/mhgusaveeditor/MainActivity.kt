package io.github.scrimas.mhgusaveeditor

import android.os.Bundle
import android.view.View
import android.view.ViewTreeObserver
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import io.github.scrimas.mhgusaveeditor.bridge.Editor
import io.github.scrimas.mhgusaveeditor.ui.App
import io.github.scrimas.mhgusaveeditor.ui.EditorTheme

class MainActivity : ComponentActivity() {
    internal val picker = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { Editor.host.picked(it.data.takeIf { _ -> it.resultCode == RESULT_OK }) }

    override fun onCreate(savedInstanceState: Bundle?) {
        Editor.start(this)
        Editor.host.activity = this
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        setContent { EditorTheme { App() } }
        // the splash screen stays until there is something to show
        val content = findViewById<View>(android.R.id.content)
        content.viewTreeObserver.addOnPreDrawListener(object : ViewTreeObserver.OnPreDrawListener {
            override fun onPreDraw(): Boolean {
                if (Editor.ready) content.viewTreeObserver.removeOnPreDrawListener(this)
                return Editor.ready
            }
        })
    }

    override fun onDestroy() {
        if (Editor.host.activity === this) Editor.host.activity = null
        super.onDestroy()
    }
}
