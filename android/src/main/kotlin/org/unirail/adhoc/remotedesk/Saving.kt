// Battery saving: how much the phone spares its battery while it shows the screen. The owner picks Off, Auto or On; the service turns that
// and the state of the battery into a level - 0 the full picture, 1 a lighter one, 2 the lightest - and the host takes the level from there
// ( host/src/video.rs, `set_saving` ): its frame rate and bitrate caps, and how seldom a still screen is sent again.

package org.unirail.adhoc.remotedesk

import android.content.Context

object Saving {
    const val OFF = 0
    const val AUTO = 1
    const val ON = 2

    /** Auto turns saving on at this battery level, in percent, or lower. */
    const val LOW = 20

    /** Saving, when on, goes to its lightest level below this battery level, if the phone is not charging. */
    const val EMPTY = 10

    // the file of the screen of the app: `MainActivity.getPreferences` opens the same one
    private fun prefs(c: Context) = c.getSharedPreferences("MainActivity", Context.MODE_PRIVATE)

    fun mode(c: Context): Int = prefs(c).getInt("saving", AUTO).coerceIn(OFF, ON)

    fun set(c: Context, mode: Int) {
        prefs(c).edit().putInt("saving", mode).apply()
    }

    /** The level for the mode and the state of the battery; `percent` -1 - not known. */
    fun level(mode: Int, percent: Int, charging: Boolean, powerSave: Boolean): Int {
        if (mode == OFF) return 0
        if (mode == AUTO && (charging || !(powerSave || percent in 0..LOW))) return 0
        return if (!charging && percent in 0 until EMPTY) 2 else 1
    }

    /** What the screen of the app says of it, e.g. "Battery saving: on, the battery is 15%", in the language of the phone. */
    fun text(c: Context, mode: Int, level: Int, percent: Int, charging: Boolean, powerSave: Boolean): String {
        val parts = arrayListOf(c.getString(if (level > 0) R.string.saving_state_on else R.string.saving_state_off))
        if (mode == OFF) return parts[0]
        if (percent >= 0) parts += c.getString(R.string.saving_battery, percent)
        if (charging) parts += c.getString(R.string.saving_charging)
        if (powerSave) parts += c.getString(R.string.saving_power_save)
        return parts.joinToString(c.getString(R.string.list_separator))
    }
}
