// The screen of the app. Before the start: the four ways as tiles, the fields of a relay for its way, one button, a new token. While the
// screen is shown: how it goes, the line to send with Copy and Share, what the host waits for, Stop; what the host says, folded under
// Details. What is not allowed yet - the control, the marks - in one card, gone once all of it is allowed.

package org.unirail.adhoc.remotedesk

import android.Manifest
import android.animation.ObjectAnimator
import android.animation.ValueAnimator
import android.app.Activity
import android.content.ComponentName
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.media.projection.MediaProjectionConfig
import android.media.projection.MediaProjectionManager
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.os.Bundle
import android.provider.Settings
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.EditText
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast

class MainActivity : Activity(), Host.Watcher {
    /** The ways, as a computer has them: the sign, the name, when. */
    private val ways by lazy {
        arrayOf(
            Triple("🏠", getString(R.string.way_wifi), getString(R.string.way_wifi_when)),
            Triple("🌍", getString(R.string.way_internet), getString(R.string.way_internet_when)),
            Triple("🤝", getString(R.string.way_relay), getString(R.string.way_relay_when)),
            Triple("⚡", getString(R.string.way_direct), getString(R.string.way_direct_when)),
        )
    }

    // ── the colours: of the night or of the day, as the phone is ──

    private val night get() = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES
    private val paper get() = if (night) 0xFF0F1115.toInt() else 0xFFF4F5F8.toInt()
    private val surface get() = if (night) 0xFF1A1D23.toInt() else 0xFFFFFFFF.toInt()
    private val edge get() = if (night) 0xFF2A2F38.toInt() else 0xFFE1E4EA.toInt()
    private val ink get() = if (night) 0xFFE9ECF1.toInt() else 0xFF15181E.toInt()
    private val muted get() = if (night) 0xFF9AA3B2.toInt() else 0xFF5B6475.toInt()
    private val accent = 0xFF3B82F6.toInt()
    private val accentSoft get() = if (night) 0xFF1B2A44.toInt() else 0xFFE8F0FE.toInt()
    private val good = 0xFF2EC25A.toInt()
    private val warn = 0xFFF5A524.toInt()
    private val bad = 0xFFEF4444.toInt()

    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()

    private fun shape(fill: Int, radius: Int, stroke: Int = 0, strokeWidth: Int = 1) = GradientDrawable().apply {
        setColor(fill)
        cornerRadius = dp(radius).toFloat()
        if (stroke != 0) setStroke(dp(strokeWidth), stroke)
    }

    private fun text(value: String, size: Float, color: Int, bold: Boolean = false) = TextView(this).apply {
        text = value
        textSize = size
        setTextColor(color)
        if (bold) typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
    }

    private fun column(vararg children: View) = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        children.forEach { addView(it) }
    }

    /** A card: a rounded surface with a hairline. */
    private fun card(vararg children: View) = column(*children).apply {
        background = shape(surface, 18, edge)
        setPadding(dp(16), dp(14), dp(16), dp(14))
    }

    private fun gap(height: Int) = View(this).apply { layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, dp(height)) }

    /** The button that does the thing: wide, round, of the colour of `fill`. */
    private fun primary(label: String, fill: Int = accent, act: () -> Unit) = TextView(this).apply {
        text = label
        textSize = 17f
        setTextColor(0xFFFFFFFF.toInt())
        typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        gravity = Gravity.CENTER
        background = shape(fill, 28)
        minHeight = dp(54)
        isClickable = true
        isFocusable = true
        setOnClickListener { act() }
    }

    /** A quieter button: an outline. */
    private fun secondary(label: String, color: Int = accent, act: () -> Unit) = TextView(this).apply {
        text = label
        textSize = 15f
        setTextColor(color)
        typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        gravity = Gravity.CENTER
        background = shape(0, 22, edge)
        minHeight = dp(44)
        setPadding(dp(18), 0, dp(18), 0)
        isClickable = true
        setOnClickListener { act() }
    }

    /** A link: a word that does something, no frame. */
    private fun link(label: String, color: Int = accent, act: () -> Unit) = text(label, 14f, color, true).apply {
        setPadding(0, dp(6), 0, dp(6))
        isClickable = true
        setOnClickListener { act() }
    }

    private fun field(hint: String, value: String, kind: Int) = EditText(this).apply {
        this.hint = hint
        setText(value)
        inputType = kind
        textSize = 15f
        setTextColor(ink)
        setHintTextColor(muted)
        background = shape(paper, 12, edge)
        setPadding(dp(14), dp(12), dp(14), dp(12))
    }

    // ── the views that change ──

    private lateinit var choose: LinearLayout
    private val tiles = ArrayList<LinearLayout>()
    private lateinit var relay: LinearLayout
    private lateinit var point: EditText
    private lateinit var password: EditText
    private lateinit var hint: TextView
    private lateinit var running: LinearLayout
    private lateinit var dot: View
    private lateinit var status: TextView
    private lateinit var lineCard: LinearLayout
    private lateinit var lineText: TextView
    private lateinit var wait: LinearLayout
    private lateinit var answerField: EditText
    private lateinit var done: TextView
    private lateinit var details: TextView
    private lateinit var log: TextView
    private lateinit var setup: LinearLayout
    private lateinit var controlRow: LinearLayout
    private lateinit var marksRow: LinearLayout
    private lateinit var filesRow: LinearLayout
    private lateinit var savingLine: TextView
    /** The Off, Auto and On buttons of every battery saving control, in that order. */
    private val savingButtons = ArrayList<TextView>()
    private var way = 0
    /** The dot of the status pulses while the screen of the app is in front only: an animation that never ends keeps the phone drawing frames. */
    private lateinit var blink: ObjectAnimator

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        actionBar?.hide()
        window.decorView.setBackgroundColor(paper)
        val prefs = getPreferences(MODE_PRIVATE)
        way = prefs.getInt("way", 0)

        val root = column().apply { setPadding(dp(20), dp(12), dp(20), dp(24)) }
        val scroll = ScrollView(this).apply { addView(root); isFillViewport = true; setBackgroundColor(paper) }
        // the bars of the system over the screen of an app of Android 15: the content keeps clear of them
        scroll.setOnApplyWindowInsetsListener { v, insets ->
            @Suppress("DEPRECATION")
            v.setPadding(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
            insets
        }

        // ── the head: the mark and the name ──
        val head = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(12), 0, dp(20)) }
        head.addView(ImageView(this).apply { setImageResource(R.drawable.launcher) }, LinearLayout.LayoutParams(dp(48), dp(48)))
        head.addView(column(text("AdHoc RemoteDesk", 26f, ink, true), text(getString(R.string.head_tagline), 14f, muted)).apply { setPadding(dp(14), 0, 0, 0) })
        root.addView(head)

        // ── before the start ──
        choose = column()
        choose.addView(text(getString(R.string.ways_title), 13f, muted, true).apply { setPadding(dp(4), 0, 0, dp(8)) })
        for (row in 0..1) {
            val line = LinearLayout(this)
            for (col in 0..1) {
                val i = row * 2 + col
                val (sign, name, whenTo) = ways[i]
                val tile = column(text(sign, 24f, ink), text(name, 16f, ink, true).apply { setPadding(0, dp(6), 0, 0) }, text(whenTo, 12f, muted)).apply {
                    setPadding(dp(14), dp(12), dp(14), dp(12))
                    isClickable = true
                    setOnClickListener { pick(i) }
                }
                tiles += tile
                line.addView(tile, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply {
                    setMargins(if (col == 0) 0 else dp(6), if (row == 0) 0 else dp(6), if (col == 0) dp(6) else 0, 0)
                })
            }
            choose.addView(line)
        }
        point = field(getString(R.string.relay_example), prefs.getString("point", "") ?: "", InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI)
        password = field(getString(R.string.relay_password_hint), prefs.getString("password", "") ?: "", InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD)
        // the relay in one line, as the page of AdHoc Relay copies it - Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉, or
        // Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉 when its address is read there: the password or the key - of the
        // relay, of a fixed port, of a user - before the first 👉 or 🌐, or > or @ typed for them, goes to its own field. The rest stays
        // as the host takes it, from that sign on
        point.addTextChangedListener(object : android.text.TextWatcher {
            override fun afterTextChanged(s: android.text.Editable) {
                val at = listOf(s.indexOf('>'), s.indexOf("👉"), s.indexOf('@'), s.indexOf("🌐")).filter { it >= 0 }.minOrNull() ?: return
                if (at <= 0) return
                password.setText(s.substring(0, at).trim())
                s.delete(0, at)
            }
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
        })
        relay = column(gap(14), text(getString(R.string.relay_title), 13f, muted, true).apply { setPadding(dp(4), 0, 0, dp(6)) }, point, gap(8), password)
        choose.addView(relay)
        hint = text("", 13f, warn).apply { setPadding(dp(4), dp(10), 0, 0); visibility = View.GONE }
        choose.addView(hint)
        // the file panel of the page: off unless its owner turns it on - and then Android's own question, in the setup card below
        val browse = Switch(this).apply { isChecked = prefs.getBoolean("browse", false) }
        // changing files in the panel: off unless its owner turns it on, and it works only with the panel itself on
        val modify = Switch(this).apply { isChecked = prefs.getBoolean("browse", false) && prefs.getBoolean("modify", false) }
        val modifyText = column(text(getString(R.string.modify_title), 16f, ink, true), text(getString(R.string.modify_about), 13f, muted).apply { setPadding(0, dp(2), 0, 0) })
        val modifyRow = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
        fun modifyShows() {
            val on = browse.isChecked
            modify.isEnabled = on
            modifyText.alpha = if (on) 1f else 0.5f
        }
        browse.setOnCheckedChangeListener { _, on ->
            prefs.edit().putBoolean("browse", on).apply()
            // the panel off: nothing of it can be changed, and a later turn of it on starts with changes off
            if (!on && modify.isChecked) modify.isChecked = false
            modifyShows()
            allowed()
        }
        modify.setOnCheckedChangeListener { _, on -> prefs.edit().putBoolean("modify", on).apply() }
        modifyShows()
        val browseText = column(text(getString(R.string.browse_title), 16f, ink, true), text(getString(R.string.browse_about), 13f, muted).apply { setPadding(0, dp(2), 0, 0) })
        val browseRow = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
        browseRow.addView(browseText, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        browseRow.addView(browse, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { setMargins(dp(10), 0, 0, 0) })
        modifyRow.addView(modifyText, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        modifyRow.addView(modify, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { setMargins(dp(10), 0, 0, 0) })
        choose.addView(gap(14))
        choose.addView(card(browseRow))
        choose.addView(gap(8))
        choose.addView(card(modifyRow))
        choose.addView(gap(8))
        choose.addView(savingCard())
        choose.addView(gap(20))
        choose.addView(primary(getString(R.string.show_screen)) { ask() })
        choose.addView(link(getString(R.string.new_token), muted) { newToken() }.apply { gravity = Gravity.CENTER; setPadding(0, dp(14), 0, dp(6)) })
        root.addView(choose)

        // ── while it is shown ──
        dot = View(this).apply { background = shape(good, 6) }
        status = text(getString(R.string.starting), 14f, muted)
        val statusRow = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
        statusRow.addView(dot, LinearLayout.LayoutParams(dp(12), dp(12)))
        savingLine = text("", 13f, muted).apply { visibility = View.GONE }
        statusRow.addView(column(text(getString(R.string.shown_title), 18f, ink, true), status, savingLine).apply { setPadding(dp(14), 0, 0, 0) })
        blink = ObjectAnimator.ofFloat(dot, "alpha", 1f, 0.25f).apply {
            duration = 900
            repeatCount = ValueAnimator.INFINITE
            repeatMode = ValueAnimator.REVERSE
        }

        lineText = text("", 16f, ink).apply { typeface = Typeface.MONOSPACE; setTextIsSelectable(true); setPadding(0, dp(8), 0, dp(14)) }
        val actions = LinearLayout(this)
        actions.addView(secondary(getString(R.string.copy)) { copy() }, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { setMargins(0, 0, dp(6), 0) })
        actions.addView(primary(getString(R.string.share)) { share() }.apply { textSize = 15f; minHeight = dp(44); background = shape(accent, 22) }, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { setMargins(dp(6), 0, 0, 0) })
        answerField = field(getString(R.string.answer_hint), "", InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS)
        done = secondary(getString(R.string.connect)) { answer() }
        wait = column(gap(14), answerField, gap(8), done).apply { visibility = View.GONE }
        lineCard = card(text(getString(R.string.line_title).uppercase(resources.configuration.locales[0]), 11f, muted, true).apply { letterSpacing = 0.08f }, lineText, actions, wait).apply { visibility = View.GONE }

        log = text("", 12f, muted).apply { typeface = Typeface.MONOSPACE; setTextIsSelectable(true); visibility = View.GONE; setPadding(dp(4), dp(4), 0, 0) }
        details = link(getString(R.string.details_closed), muted) {
            log.visibility = if (log.visibility == View.VISIBLE) View.GONE else View.VISIBLE
            details.text = getString(if (log.visibility == View.VISIBLE) R.string.details_open else R.string.details_closed)
        }

        running = column(card(statusRow), gap(8), savingCard(), gap(12), lineCard, gap(8), details, log, gap(12),
            secondary(getString(R.string.stop), bad) { startService(Intent(this, HostService::class.java).setAction(HostService.STOP)) }).apply { visibility = View.GONE }
        root.addView(running)

        // ── what is not allowed yet ──
        controlRow = permission(
            getString(R.string.control_title), getString(R.string.control_how),
            getString(R.string.turn_on), { openControl() }, "control",
            getString(R.string.control_grey), "restricted",
        )
        marksRow = permission(
            getString(R.string.marks_title), getString(R.string.marks_about),
            getString(R.string.allow), { startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName"))) }, "over",
        )
        filesRow = permission(
            getString(R.string.files_title), getString(R.string.files_about),
            getString(R.string.allow), { openAllFiles() }, "files",
        )
        setup = column(gap(20), text(getString(R.string.setup_title), 13f, muted, true).apply { setPadding(dp(4), 0, 0, dp(8)) }, controlRow, gap(8), marksRow, gap(8), filesRow)
        root.addView(setup)

        setContentView(scroll)
        pick(way)
        // the encoders of the phone are looked for here, off the main thread: the service asks for them at its start, and the search takes a while
        Thread({ attempt { Encoders.of(Encoders.H264) } }, "encoders").apply { priority = Thread.MIN_PRIORITY }.start()
    }

    /**
     * Battery saving: Off, Auto or On. It is in the card of the start and in the card of the screen shown, the same choice: a change in one
     * lights both, and the running service takes it at once - no restart.
     */
    private fun savingCard(): LinearLayout {
        val bar = LinearLayout(this)
        for ((i, name) in arrayOf(getString(R.string.saving_off), getString(R.string.saving_auto), getString(R.string.saving_on)).withIndex()) {
            val b = text(name, 15f, ink, true).apply {
                gravity = Gravity.CENTER
                minHeight = dp(40)
                isClickable = true
                setOnClickListener {
                    Saving.set(this@MainActivity, i)
                    savingShows()
                    Host.service?.refreshSaving()
                }
            }
            savingButtons += b
            bar.addView(b, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { setMargins(if (i == 0) 0 else dp(6), 0, 0, 0) })
        }
        savingShows()
        return card(
            text(getString(R.string.saving_title), 16f, ink, true),
            text(getString(R.string.saving_about, Saving.LOW), 13f, muted).apply { setPadding(0, dp(2), 0, dp(10)) },
            bar,
        )
    }

    /** The button of the mode in use lit, in every saving card. */
    private fun savingShows() {
        val mode = Saving.mode(this)
        savingButtons.forEachIndexed { n, b ->
            val lit = n % 3 == mode
            b.background = if (lit) shape(accent, 12) else shape(0, 12, edge)
            b.setTextColor(if (lit) 0xFFFFFFFF.toInt() else ink)
        }
    }

    /** A row of what is not allowed yet: what it is for, the button that opens its settings, how on this phone. */
    private fun permission(title: String, about: String, button: String, act: () -> Unit, how: String, tip: String? = null, tipHow: String? = null): LinearLayout {
        val head = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
        head.addView(column(text(title, 16f, ink, true), text(about, 13f, muted).apply { setPadding(0, dp(2), 0, 0) }), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        head.addView(secondary(button) { act() }.apply { minHeight = dp(38) }, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { setMargins(dp(10), 0, 0, 0) })
        val box = card(head, link(getString(R.string.how_on_phone)) { search(how) })
        if (tip != null && tipHow != null) box.addView(link(tip, muted) { search(tipHow) })
        return box
    }

    override fun onResume() {
        super.onResume()
        Host.watcher = this
        // the service may not have started the host yet when this window comes back from the consent
        val on = Host.running || Host.starting
        choose.visibility = if (on) View.GONE else View.VISIBLE
        running.visibility = if (on) View.VISIBLE else View.GONE
        replay()
        if (on) blink.start() else blink.cancel()
        Host.line?.let { line(it) }
        saving(Host.savingText)
        waits()
        allowed()
    }

    override fun onPause() {
        super.onPause()
        if (Host.watcher === this) Host.watcher = null
        blink.cancel()
        dot.alpha = 1f
    }

    /** What is allowed, as the settings have it - not whether the service has come up yet: it comes a moment after the app. */
    private fun allowed() {
        val mine = ComponentName(this, ControlService::class.java)
        val enabled = Settings.Secure.getString(contentResolver, Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES) ?: ""
        val control = enabled.split(':').any { ComponentName.unflattenFromString(it) == mine }
        val marks = Settings.canDrawOverlays(this)
        // asked for only when the owner turned the panel of files on
        val files = !getPreferences(MODE_PRIVATE).getBoolean("browse", false) || allFiles()
        controlRow.visibility = if (control) View.GONE else View.VISIBLE
        marksRow.visibility = if (marks) View.GONE else View.VISIBLE
        filesRow.visibility = if (files) View.GONE else View.VISIBLE
        setup.visibility = if (control && marks && files) View.GONE else View.VISIBLE
    }

    /** The way `i`: its tile lit, the fields of a relay for its way only. */
    private fun pick(i: Int) {
        way = i
        tiles.forEachIndexed { n, tile -> tile.background = if (n == i) shape(accentSoft, 16, accent, 2) else shape(surface, 16, edge) }
        relay.visibility = if (i == 2) View.VISIBLE else View.GONE
        hint.visibility = View.GONE
    }

    /** Where the host waits for its user: directly, the answer of the page. */
    private fun waits() {
        wait.visibility = if (Host.running && Host.line != null && way == 3) View.VISIBLE else View.GONE
    }

    /** What the owner let the viewers do, for the host: `--allow browse`, and with the second switch `--allow browse,modify`; changes need the panel. */
    private fun allowArguments(): Array<String> {
        val prefs = getPreferences(MODE_PRIVATE)
        if (!prefs.getBoolean("browse", false)) return emptyArray()
        return arrayOf("--allow", if (prefs.getBoolean("modify", false)) "browse,modify" else "browse")
    }

    /** The app may read and write all the files of the phone but the private folders of the other apps. */
    private fun allFiles() = Build.VERSION.SDK_INT >= 30 && Environment.isExternalStorageManager()

    /** Opens the screen of Android where "all files access" of this app is turned on: only the user can turn it on. */
    private fun openAllFiles() {
        if (Build.VERSION.SDK_INT < 30) return
        try {
            startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName")))
        } catch (e: android.content.ActivityNotFoundException) {
            startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION))
        }
    }

    /** Opens the settings of accessibility: Android scrolls to the service and lights it up where it can. */
    private fun openControl() {
        val service = ComponentName(this, ControlService::class.java).flattenToString()
        startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
            .putExtra(":settings:fragment_args_key", service)
            .putExtra(":settings:show_fragment_args", Bundle().apply { putString(":settings:fragment_args_key", service) }))
    }

    /**
     * Searches the web for how to do `what` on this phone: its maker and its Android in the words - every maker names and places
     * its settings its own way.
     */
    private fun search(what: String) {
        val phone = "${Build.MANUFACTURER} Android ${Build.VERSION.RELEASE}"
        val words = getString(when (what) {
            "control" -> R.string.search_control
            "restricted" -> R.string.search_restricted
            "files" -> R.string.search_files
            else -> R.string.search_overlay
        })
        val query = "$phone $words"
        try {
            startActivity(Intent(Intent.ACTION_WEB_SEARCH).putExtra(android.app.SearchManager.QUERY, query))
        } catch (e: android.content.ActivityNotFoundException) {
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://www.google.com/search?q=" + Uri.encode(query))))
        }
    }

    // ── the start: the permissions, the consent of Android to show the screen, the service ──

    private fun ask() {
        if (way == 2 && (point.text.isBlank() || password.text.length != 16)) {
            hint.text = getString(R.string.relay_missing, getString(R.string.relay_example))
            hint.visibility = View.VISIBLE
            return
        }
        // the relay kept as it is shown: with its emoji, whatever signs were typed
        getPreferences(MODE_PRIVATE).edit().putInt("way", way).putString("point", pretty(point.text.toString())).putString("password", password.text.toString()).apply()
        // the sound of the phone needs the microphone permission; the notification its own on Android 13
        val wanted = mutableListOf(Manifest.permission.RECORD_AUDIO)
        if (Build.VERSION.SDK_INT >= 33) wanted += Manifest.permission.POST_NOTIFICATIONS
        val missing = wanted.filter { checkSelfPermission(it) != android.content.pm.PackageManager.PERMISSION_GRANTED }
        if (missing.isNotEmpty()) requestPermissions(missing.toTypedArray(), 1) else consent()
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        consent() // without them the screen is shown all the same
    }

    private fun consent() {
        val manager = getSystemService(MediaProjectionManager::class.java)
        // the whole screen: the viewer works with the phone, not one app of it
        val intent = if (Build.VERSION.SDK_INT >= 34) manager.createScreenCaptureIntent(MediaProjectionConfig.createConfigForDefaultDisplay()) else manager.createScreenCaptureIntent()
        @Suppress("DEPRECATION")
        startActivityForResult(intent, 1)
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        @Suppress("DEPRECATION")
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK || data == null) {
            hint.text = getString(R.string.hint_denied)
            hint.visibility = View.VISIBLE
            return
        }
        val arguments = when (way) {
            2 -> arrayOf("--relay", point.text.toString().trim(), "--relay-password", password.text.toString())
            3 -> arrayOf("--direct")
            else -> emptyArray<String>()
        } + allowArguments() + arrayOf("--token", token())
        Host.starting = true
        startForegroundService(
            Intent(this, HostService::class.java)
                .putExtra(HostService.CONSENT_CODE, resultCode)
                .putExtra(HostService.CONSENT_DATA, data)
                .putExtra(HostService.WAY, way)
                .putExtra(HostService.ARGUMENTS, arguments)
        )
        choose.visibility = View.GONE
        running.visibility = View.VISIBLE
    }

    // ── the token: kept for good, as the program of a computer keeps it ( host/src/menu.rs ) - the line stays the same from start to
    // start; a new one only when asked ──

    /** The token kept; none yet - a new one, kept. */
    private fun token(): String {
        val prefs = getPreferences(MODE_PRIVATE)
        prefs.getString("token", null)?.takeIf { it.isNotEmpty() }?.let { return it }
        val token = freshToken()
        prefs.edit().putString("token", token).apply()
        return token
    }

    /** A new token kept: each line given before has the old one. */
    private fun newToken() {
        getPreferences(MODE_PRIVATE).edit().putString("token", freshToken()).apply()
        Toast.makeText(this, R.string.new_token_done, Toast.LENGTH_LONG).show()
    }

    /** 20 characters, 100 bits, of the letters and digits of the host ( host/src/session.rs, `ALPHABET` ): none mistaken for another. */
    private fun freshToken(): String {
        val alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789"
        val bytes = ByteArray(20).also { java.security.SecureRandom().nextBytes(it) }
        return String(CharArray(bytes.size) { alphabet[bytes[it].toInt() and 31] })
    }

    // ── while it runs ──

    override fun news(news: Host.News) {
        if (log.text.isNotEmpty()) log.append("\n")
        log.append("${news.sign} ${news.text}")
        // the status: what happened last, of the news that tell how it goes
        if (news.tone != 5) status.text = news.text
        if (news.tone == 4) dot.background = shape(bad, 6)
    }

    /** The news kept so far, shown again as `news` shows them - but as one text: not 300 appends to a view that can be selected. */
    private fun replay() {
        val all = Host.news
        log.text = all.joinToString("\n") { "${it.sign} ${it.text}" }
        all.lastOrNull { it.tone != 5 }?.let { status.text = it.text }
        if (all.any { it.tone == 4 }) dot.background = shape(bad, 6)
    }

    override fun line(line: String) {
        lineText.text = line
        lineCard.visibility = View.VISIBLE
        waits()
    }

    /** The host did not start: Android refused the service, or the screen: back to the choice. */
    override fun stopped() {
        choose.visibility = View.VISIBLE
        running.visibility = View.GONE
        blink.cancel()
        dot.alpha = 1f
    }

    override fun saving(text: String) {
        savingLine.text = text
        savingLine.visibility = if (text.isEmpty()) View.GONE else View.VISIBLE
    }

    private fun copy() {
        val line = Host.line ?: return
        Secret.copy(this, line, forget = false) // the user asked: it stays until something else is copied, but marked secret
        Toast.makeText(this, R.string.line_copied, Toast.LENGTH_SHORT).show()
    }

    private fun share() {
        val line = Host.line ?: return
        startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, line), getString(R.string.line_send)))
    }

    private fun answer() {
        val text = answerField.text.toString().trim()
        if (text.isEmpty()) return
        Host.answer(text.toByteArray())
        answerField.setText("")
    }

    // the line of a relay as people see it, as host/src/relay.rs makes it: the signs of the keyboard - > @ ? ! - as their emoji, 👉 🌐
    // 👀 ✏️; what makes an emoji coloured, and the colour of skin, left out first; the spaces around it too
    private fun pretty(line: String): String {
        val out = StringBuilder()
        var i = 0
        val text = line.trim()
        while (i < text.length) {
            val c = text.codePointAt(i)
            i += Character.charCount(c)
            when (c) {
                0xFE0F, in 0x1F3FB..0x1F3FF -> {}
                '>'.code, 0x1F449 -> out.append("👉")
                '@'.code, 0x1F310 -> out.append("🌐")
                '?'.code, 0x1F440 -> out.append("👀")
                '!'.code, 0x270F -> out.append("✏️")
                else -> out.appendCodePoint(c)
            }
        }
        return out.toString()
    }
}
