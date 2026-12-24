// The line of the host carries the token that gives the control of the phone: it is put on the clipboard as a secret. Android 13 and later
// hide what is marked so ( the preview of the clipboard shows no text ) and the keyboards that heed it keep it out of their history. The
// line that was put there by itself is taken away again after a minute, if nothing else was copied meanwhile.

package org.unirail.adhoc.remotedesk

import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.PersistableBundle

object Secret {
    /** The mark of our clip in its description: that one is there still, whatever the apps may not read of it. */
    private const val STAMP = "org.unirail.adhoc.remotedesk.stamp"

    /** How long the line stays on the clipboard when it was put there without the user asking for it. */
    const val KEPT_MS = 60_000L

    private val main = Handler(Looper.getMainLooper())
    private var stamp = 0L
    private var forget: Runnable? = null

    /** `text` on the clipboard, marked sensitive ( Android 13 and later ). `forget` - it is taken off after `KEPT_MS`. On the main thread. */
    fun copy(context: Context, text: String, forget: Boolean) {
        val manager = context.getSystemService(ClipboardManager::class.java)
        val mine = ++stamp
        val clip = ClipData.newPlainText("RemoteDesk", text)
        clip.description.extras = PersistableBundle().apply {
            if (Build.VERSION.SDK_INT >= 33) putBoolean(ClipDescription.EXTRA_IS_SENSITIVE, true)
            putLong(STAMP, mine)
        }
        manager.setPrimaryClip(clip)
        this.forget?.let { main.removeCallbacks(it) }
        this.forget = null
        if (!forget) return
        val gone = Runnable {
            // the description can be read from the background, the text cannot: the clip is ours when it carries our stamp
            val now = attemptOrNull { manager.primaryClipDescription?.extras?.getLong(STAMP, 0L) }
            if (now == mine) attempt { manager.clearPrimaryClip() }
        }
        this.forget = gone
        main.postDelayed(gone, KEPT_MS)
    }

    private inline fun <T> attemptOrNull(f: () -> T): T? = try {
        f()
    } catch (_: Throwable) {
        null
    }
}
