// Text and pictures from the phone to the computer. Android lets an app read the clipboard only while it is in front, so the user of
// the phone sends them: selects text in any app and picks "To the computer" in the menu of the selection, shares text or a picture to
// AdHoc RemoteDesk ( SendActivity - the only one of the two other apps can start ), or presses "Send the clipboard" in the notification
// ( ClipboardActivity, which only this app can start ): that window, unseen, comes in front for a moment and reads the clipboard then.
// A picture goes as PNG: one of another kind is made PNG here.

package org.unirail.adhoc.remotedesk

import android.app.Activity
import android.content.ClipboardManager
import android.content.Intent
import android.os.Bundle
import android.widget.Toast

/** A picture goes to the computer as PNG, at most this many bytes. */
private const val LARGEST = 16 * 1024 * 1024

/** What a share or a selection of another app brings: text, or a picture. */
class SendActivity : Activity() {
    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        if (intent?.action == Intent.ACTION_SEND && intent.type?.startsWith("image/") == true) {
            @Suppress("DEPRECATION")
            val uri: android.net.Uri? = if (android.os.Build.VERSION.SDK_INT >= 33) intent.getParcelableExtra(Intent.EXTRA_STREAM, android.net.Uri::class.java)
            else intent.getParcelableExtra(Intent.EXTRA_STREAM)
            return sendPicture(uri)
        }
        val text = when (intent?.action) {
            Intent.ACTION_PROCESS_TEXT -> intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)
            Intent.ACTION_SEND -> intent.getCharSequenceExtra(Intent.EXTRA_TEXT)
            else -> null
        }
        sendText(text)
    }
}

/**
 * The clipboard of the phone to the computer: asked for by the notification and by the service of the control, never by another app -
 * this window is not exported. It reads the clipboard once it has the focus: Android lets only the app in front do that.
 */
class ClipboardActivity : Activity() {
    private var read = false

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus || read) return
        read = true
        val clip = getSystemService(ClipboardManager::class.java).primaryClip
        val item = clip?.takeIf { it.itemCount > 0 }?.getItemAt(0)
        val uri = item?.uri
        if (uri != null && (contentResolver.getType(uri)?.startsWith("image/") == true)) return sendPicture(uri)
        sendText(item?.coerceToText(this))
    }
}

/** At most `max` bytes of the stream: one that is longer is not read to its end. */
private fun java.io.InputStream.readUpTo(max: Int): ByteArray {
    val out = java.io.ByteArrayOutputStream()
    val buffer = ByteArray(64 * 1024)
    while (out.size() < max) {
        val n = read(buffer, 0, minOf(buffer.size, max - out.size()))
        if (n < 0) break
        out.write(buffer, 0, n)
    }
    return out.toByteArray()
}

/** The picture at `uri` to the computer, as PNG. Read and made PNG off the main thread: a photo is megabytes and takes seconds. */
private fun Activity.sendPicture(uri: android.net.Uri?) {
    Thread({
        val png = uri?.let {
            runCatching {
                // one byte more than the largest: enough to tell it is too large, and a stream of any length is not held in memory
                if (contentResolver.getType(it) == "image/png") contentResolver.openInputStream(it)?.use { s -> s.readUpTo(LARGEST + 1) }
                else contentResolver.openInputStream(it)?.use { s -> android.graphics.BitmapFactory.decodeStream(s) }?.let { bitmap ->
                    java.io.ByteArrayOutputStream().also { out ->
                        bitmap.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, out)
                        bitmap.recycle()
                    }.toByteArray()
                }
            }.getOrNull()
        }
        val tooLarge = png != null && png.size > LARGEST
        // the host takes it on this thread too: that is no work for the main one
        if (Host.running && png != null && png.isNotEmpty() && !tooLarge) Host.clipImage(png)
        runOnUiThread {
            when {
                !Host.running -> Toast.makeText(this, R.string.send_start_first_picture, Toast.LENGTH_LONG).show()
                png == null || png.isEmpty() -> Toast.makeText(this, R.string.send_no_picture, Toast.LENGTH_SHORT).show()
                tooLarge -> Toast.makeText(this, R.string.send_too_large, Toast.LENGTH_LONG).show()
                else -> Toast.makeText(this, R.string.send_picture_done, Toast.LENGTH_SHORT).show()
            }
            finish()
        }
    }, "picture").start()
}

private fun Activity.sendText(text: CharSequence?) {
    when {
        !Host.running -> Toast.makeText(this, R.string.send_start_first_text, Toast.LENGTH_LONG).show()
        text.isNullOrEmpty() -> Toast.makeText(this, R.string.send_no_text, Toast.LENGTH_SHORT).show()
        else -> {
            Host.clip(text.toString().toByteArray())
            Toast.makeText(this, R.string.send_text_done, Toast.LENGTH_SHORT).show()
        }
    }
    finish()
}
