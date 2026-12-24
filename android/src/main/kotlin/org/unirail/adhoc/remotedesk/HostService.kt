// The service that shows the screen of the phone: in the foreground while it does, as Android wants of MediaProjection, with its
// notification - send the clipboard to the computer, stop. One virtual display mirrors the screen for the whole time ( Android 14
// lets a MediaProjection make one ); the encoder of each video of the host is set as its surface, and the display takes its size.

package org.unirail.adhoc.remotedesk

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.ClipData
import android.content.BroadcastReceiver
import android.content.ClipboardManager
import android.content.ComponentCallbacks
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.PixelFormat
import android.hardware.display.DisplayManager
import android.hardware.display.VirtualDisplay
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioPlaybackCaptureConfiguration
import android.media.AudioRecord
import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaCodecList
import android.media.MediaFormat
import android.media.projection.MediaProjection
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.os.BatteryManager
import android.os.Bundle
import android.os.Environment
import android.os.Handler
import android.os.HandlerThread
import android.os.IBinder
import android.os.Looper
import android.os.Process
import android.provider.Settings
import android.util.Range
import android.view.Display
import android.view.Gravity
import android.view.Surface
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageView
import java.io.File
import java.nio.ByteBuffer
import java.util.concurrent.atomic.AtomicInteger

class HostService : Service() {
    companion object {
        const val STOP = "org.unirail.adhoc.remotedesk.STOP"
        const val CONSENT_CODE = "code"
        const val CONSENT_DATA = "data"
        const val WAY = "way"
        const val ARGUMENTS = "arguments"
        private const val CHANNEL = "host"
        private const val NOTIFICATION = 1
    }

    private val main = Handler(Looper.getMainLooper())
    private var projection: MediaProjection? = null
    private var display: VirtualDisplay? = null
    private var width = 0
    private var height = 0
    private var dpi = 0

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == STOP) {
            stop()
            return START_NOT_STICKY
        }
        if (projection != null || intent == null) return START_NOT_STICKY
        // the foreground first: Android gives the projection to a service of its kind only
        val type = if (Build.VERSION.SDK_INT >= 29) ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION else 0
        try {
            startForeground(NOTIFICATION, notification(), type)
        } catch (e: RuntimeException) {
            // Android refuses a foreground service it did not expect ( the app was not in front ): the app lives, the screen of it is told
            android.util.Log.e("RemoteDesk", "the foreground service", e)
            return failed()
        }
        val manager = getSystemService(MediaProjectionManager::class.java)
        @Suppress("DEPRECATION")
        val data: Intent? = if (Build.VERSION.SDK_INT >= 33) intent.getParcelableExtra(CONSENT_DATA, Intent::class.java) else intent.getParcelableExtra(CONSENT_DATA)
        // a consent that was used already, or has run out, is refused by the system with an exception: the service ends, the app lives
        val p = data?.let { runCatching { manager.getMediaProjection(intent.getIntExtra(CONSENT_CODE, 0), it) }.getOrNull() }
        if (p == null) return failed()
        projection = p
        p.registerCallback(object : MediaProjection.Callback() {
            override fun onStop() {
                Host.ended()
                // Android stops it when the phone locks, or when its user stops it: the notification says it ended
                main.post { stop(ended = true) }
            }
        }, main)
        measure()
        display = runCatching { p.createVirtualDisplay("RemoteDesk", width, height, dpi, DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, null, null, null) }.getOrNull()
        if (display == null) return failed()
        Host.service = this
        // before anything of the host is said: its words are in the language of the app
        Host.setLanguage(Host.languageTag(this).toByteArray())
        Host.screen(width, height, dpi)
        registerComponentCallbacks(turns)
        // before the host starts: its first video is made at the level of the battery as it is
        watchPower()
        Encoders.tell()
        awake()
        val arguments = (intent.getStringArrayExtra(ARGUMENTS) ?: emptyArray()) + arrayOf("--key", File(filesDir, "host.key").path)
        val downloads = getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS) ?: File(filesDir, "Download")
        Host.running = true
        Host.start(
            intent.getIntExtra(WAY, 0),
            arguments.map { it.toByteArray() }.toTypedArray(),
            Build.MODEL.toByteArray(),
            File(applicationInfo.nativeLibraryDir, "libadhoc-crypto-0.1.so").path.toByteArray(),
            downloads.path.toByteArray(),
        )
        Host.control(ControlService.running != null)
        return START_NOT_STICKY
    }

    /** The host did not start: the screen of the app waits for it no more, and the service ends. */
    private fun failed(): Int {
        Host.starting = false
        main.post { Host.watcher?.stopped() }
        stop()
        return START_NOT_STICKY
    }

    /** The size of the screen in pixels, as it stands now. */
    private fun measure() {
        val wm = getSystemService(WindowManager::class.java)
        if (Build.VERSION.SDK_INT >= 30) {
            val b = wm.maximumWindowMetrics.bounds
            width = b.width()
            height = b.height()
        } else {
            val m = android.util.DisplayMetrics()
            @Suppress("DEPRECATION")
            wm.defaultDisplay.getRealMetrics(m)
            width = m.widthPixels
            height = m.heightPixels
        }
        dpi = resources.displayMetrics.densityDpi
    }

    /** The screen turned: the host makes its video again for the new size. */
    private val turns = object : ComponentCallbacks {
        override fun onConfigurationChanged(newConfig: Configuration) {
            val (w, h) = width to height
            measure()
            if (w != width || h != height) Host.screen(width, height, dpi)
        }

        @Deprecated("Deprecated in Java")
        override fun onLowMemory() {}
    }

    // ── saving of the battery: the mode of the owner and the state of the battery make the level of the video ──

    @Volatile private var percent = -1
    @Volatile private var charging = false
    @Volatile private var powerSave = false
    /** 0 - the full picture, 1 - lighter, 2 - the lightest: what the next encoder is made at. */
    @Volatile private var level = 0

    private val power = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            when (intent.action) {
                Intent.ACTION_POWER_CONNECTED -> charging = true
                Intent.ACTION_POWER_DISCONNECTED -> charging = false
            }
            readPower(intent)
            refreshSaving()
        }
    }

    private fun readPower(i: Intent?) {
        if (i != null && i.hasExtra(BatteryManager.EXTRA_LEVEL)) {
            val l = i.getIntExtra(BatteryManager.EXTRA_LEVEL, -1)
            val scale = i.getIntExtra(BatteryManager.EXTRA_SCALE, -1)
            percent = if (l >= 0 && scale > 0) l * 100 / scale else -1
            charging = i.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != 0
        }
        powerSave = getSystemService(android.os.PowerManager::class.java).isPowerSaveMode
    }

    /** Listens while the service runs only; `stop` lets go of it. */
    private fun watchPower() {
        val filter = IntentFilter().apply {
            addAction(Intent.ACTION_BATTERY_CHANGED)
            addAction(Intent.ACTION_POWER_CONNECTED)
            addAction(Intent.ACTION_POWER_DISCONNECTED)
            addAction(android.os.PowerManager.ACTION_POWER_SAVE_MODE_CHANGED)
        }
        // the battery broadcast is sticky: the call gives its last state at once
        val last = if (Build.VERSION.SDK_INT >= 33) registerReceiver(power, filter, Context.RECEIVER_NOT_EXPORTED) else registerReceiver(power, filter)
        readPower(last)
        refreshSaving()
    }

    /** The level again, for a new state of the battery or a new mode: the host is told when the level changed, the screen of the app when the words did. */
    fun refreshSaving() {
        val mode = Saving.mode(this)
        val now = Saving.level(mode, percent, charging, powerSave)
        val words = Saving.text(this, mode, now, percent, charging, powerSave)
        val before = level
        // the level first: the host restarts its video at the change, and the new encoder reads it
        level = now
        if (now != before) Host.saving(now)
        if (words != Host.savingText) {
            Host.savingText = words
            main.post { Host.watcher?.saving(words) }
        }
    }

    private fun stop(ended: Boolean = false) {
        Host.service = null
        attempt { unregisterReceiver(power) }
        Host.savingText = ""
        attempt { Host.saving(0) }
        attempt { asleep() }
        attempt { overlayGone() }
        attempt { soundStop() }
        attempt { micStop() }
        attempt { videoStop() }
        attempt { display?.release() }
        attempt { projection?.stop() }
        // the application holds what is registered with it: the service would stay in memory with the callback
        attempt { unregisterComponentCallbacks(turns) }
        stopForeground(STOP_FOREGROUND_REMOVE)
        if (ended && Host.running) attempt { told() }
        stopSelf()
        // the host has no end of its own: its process ends with the app
        if (Host.running) Process.killProcess(Process.myPid())
    }

    // ── the screen stays on while it is shown: Android stops showing it when the phone locks ──

    /** A window of nothing that keeps the screen on: over the other apps, or of the service of the control. */
    private var keeper: android.view.View? = null
    private var keeperBy: WindowManager? = null
    private var wake: android.os.PowerManager.WakeLock? = null

    private fun awake() {
        val type = when {
            Settings.canDrawOverlays(this) -> WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY
            ControlService.running != null -> WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY
            else -> 0
        }
        if (type != 0) {
            val context: android.content.Context = if (type == WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY) ControlService.running!! else this
            val wm = context.getSystemService(WindowManager::class.java)
            val v = android.view.View(context)
            val p = WindowManager.LayoutParams(1, 1, type,
                WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE or WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON,
                PixelFormat.TRANSLUCENT)
            p.gravity = Gravity.TOP or Gravity.START
            if (runCatching { wm.addView(v, p) }.isSuccess) {
                keeper = v
                keeperBy = wm
                return
            }
        }
        // neither: the screen dims, but stays on
        @Suppress("DEPRECATION")
        wake = getSystemService(android.os.PowerManager::class.java).newWakeLock(android.os.PowerManager.SCREEN_DIM_WAKE_LOCK, "RemoteDesk:shown").apply { acquire() }
    }

    private fun asleep() {
        keeper?.let { v -> attempt { keeperBy?.removeView(v) } }
        keeper = null
        keeperBy = null
        wake?.let { if (it.isHeld) it.release() }
        wake = null
    }

    /** The notification that the screen is no longer shown. */
    private fun told() {
        val open = PendingIntent.getActivity(this, 3, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
        getSystemService(NotificationManager::class.java).notify(2, Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.icon)
            .setContentTitle(getString(R.string.ended_title))
            .setContentText(getString(R.string.ended_text))
            .setContentIntent(open)
            .setAutoCancel(true)
            .build())
    }

    // ── the notification ──

    private fun notification(): Notification {
        val nm = getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel(CHANNEL, getString(R.string.channel_name), NotificationManager.IMPORTANCE_LOW))
        val flags = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), flags)
        val send = PendingIntent.getActivity(this, 1, Intent(this, ClipboardActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK), flags)
        val stop = PendingIntent.getService(this, 2, Intent(this, HostService::class.java).setAction(STOP), flags)
        return Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.icon)
            .setContentTitle(getString(R.string.notify_title))
            .setContentText(getString(R.string.notify_text))
            .setContentIntent(open)
            .setOngoing(true)
            .addAction(Notification.Action.Builder(null, getString(R.string.notify_send), send).build())
            .addAction(Notification.Action.Builder(null, getString(R.string.stop), stop).build())
            .build()
    }

    /**
     * A picture, PNG, on the clipboard of the phone: a file of the app, given to the apps that paste it by ClipProvider. The file is
     * written on the calling thread - a picture is megabytes, the main thread has frames to draw - the clipboard is set on the main one.
     */
    fun copyImage(png: ByteArray) {
        val folder = ClipProvider.folder(this)
        folder.listFiles()?.forEach { it.delete() }
        val file = File(folder, "picture-${System.currentTimeMillis()}.png")
        file.writeBytes(png)
        val uri = android.net.Uri.parse("content://${ClipProvider.AUTHORITY}/${file.name}")
        main.post { attempt { getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newUri(contentResolver, "picture", uri)) } }
    }

    /** `text` on the clipboard of the phone. */
    fun copy(text: String) {
        getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("RemoteDesk", text))
    }

    // ── the video: the encoder of the phone behind the virtual display ──

    // read by the threads of the host and of the codec while videoStart and videoStop change them
    @Volatile private var codec: MediaCodec? = null
    @Volatile private var surface: Surface? = null
    private var output: HandlerThread? = null
    @Volatile private var encoding = false
    @Volatile private var paused = false

    /** What the encoder takes of bitrates: the one of the encoder running, null - none. */
    @Volatile private var rates: Range<Int>? = null

    /** The refresh rate of the screen of the phone: the display makes no more frames than that, and the encoder is asked for no more. */
    private fun refresh(): Int {
        val d = getSystemService(DisplayManager::class.java).getDisplay(Display.DEFAULT_DISPLAY)
        return if (d != null) Math.round(d.refreshRate) else 60
    }

    /**
     * A new encoder for frames of `fps` a second at `bitrate`, its surface on the display: fps << 56 | width << 32 | height of its frames,
     * the fps being what the encoder and the screen can give of the asked one. `kind` 0 - H.264, 1 - H.265 ( the phone has a hardware
     * encoder for it, or 0 comes back ).
     */
    @Synchronized
    fun videoStart(fps: Int, bitrate: Int, kind: Int): Long {
        videoStop()
        val mime = Encoders.mime(kind)
        val info = Encoders.of(kind)
        if (info == null && kind != Encoders.H264) return 0L
        val c = if (info != null) MediaCodec.createByCodecName(info.name) else MediaCodec.createEncoderByType(mime)
        try {
            val caps = c.codecInfo.getCapabilitiesForType(mime)
            val video = caps.videoCapabilities ?: error("the encoder tells no video capabilities")
            // the rate asked for, no more than the screen shows: a phone at 60 Hz makes no frame more, and an encoder asked for it would only draw power
            // saving the battery: the host caps its rate too ( host/src/video.rs ), the same numbers here make the encoder start at them
            val saves = level
            val want = minOf(fps, refresh(), 120, rateCap(saves)).coerceAtLeast(1)
            val least = minOf(want, 30)
            // the largest size the encoder takes at a useful rate, of the shape of the screen; saving starts smaller
            var scale = when (saves) { 0 -> 1.0; 1 -> 0.75; else -> 0.5 }
            var w: Int
            var h: Int
            var rate: Int
            while (true) {
                w = (width * scale).toInt() / video.widthAlignment * video.widthAlignment
                h = (height * scale).toInt() / video.heightAlignment * video.heightAlignment
                rate = want
                var fits = video.isSizeSupported(w, h)
                if (fits) {
                    val top = video.getSupportedFrameRatesFor(w, h).upper.toInt()
                    if (top < least) fits = false else rate = minOf(want, top)
                }
                if (fits || scale < 0.2) break
                scale *= 0.9
            }
            val bits = video.bitrateRange.clamp(minOf(bitrate, bitCap(saves)))
            val format = MediaFormat.createVideoFormat(mime, w, h).apply {
                setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatSurface)
                setInteger(MediaFormat.KEY_BIT_RATE, bits)
                setInteger(MediaFormat.KEY_FRAME_RATE, rate)
                setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 10)
                // a screen that stands still gives a frame now and then: a key frame asked for comes. Saving makes it seldom: each frame
                // wakes the encoder, the host and the network
                setLong(MediaFormat.KEY_REPEAT_PREVIOUS_FRAME_AFTER, when (saves) { 0 -> 250_000L; 1 -> 1_500_000L; else -> 2_000_000L })
                setFloat(MediaFormat.KEY_MAX_FPS_TO_ENCODER, rate.toFloat())
                // the parameter sets before each key frame, where the encoder does it; the host puts them there where it does not
                setInteger(MediaFormat.KEY_PREPEND_HEADER_TO_SYNC_FRAMES, 1)
                setInteger(MediaFormat.KEY_MAX_B_FRAMES, 0)
                // real time: the encoder works at the pace of the frames, not faster ( Short.MAX_VALUE would run it at its top clock )
                setInteger(MediaFormat.KEY_PRIORITY, 0)
                setInteger(MediaFormat.KEY_OPERATING_RATE, rate)
                if (Build.VERSION.SDK_INT >= 30) {
                    setInteger(MediaFormat.KEY_LATENCY, 1)
                    setInteger(MediaFormat.KEY_LOW_LATENCY, 1)
                }
                if (caps.encoderCapabilities?.isBitrateModeSupported(MediaCodecInfo.EncoderCapabilities.BITRATE_MODE_CBR) == true) {
                    setInteger(MediaFormat.KEY_BITRATE_MODE, MediaCodecInfo.EncoderCapabilities.BITRATE_MODE_CBR)
                }
            }
            return begin(c, format, w, h, rate, video.bitrateRange)
        } catch (e: Throwable) {
            attempt { c.release() }
            attempt { output?.quit() }
            output = null
            throw e
        }
    }

    /** The most frames a second at a saving level. */
    private fun rateCap(saves: Int) = when (saves) { 0 -> 120; 1 -> 30; else -> 15 }

    /** The most bits a second at a saving level. */
    private fun bitCap(saves: Int) = when (saves) { 0 -> Int.MAX_VALUE; 1 -> 6_000_000; else -> 3_000_000 }

    /**
     * Configures and starts `c`, puts its surface on the display. The units come by the callback of the codec, on a thread of its own: the
     * encoder wakes a thread when a unit is ready, and not ten times a second to ask for one.
     */
    private fun begin(c: MediaCodec, format: MediaFormat, w: Int, h: Int, rate: Int, bitrates: Range<Int>): Long {
        val thread = HandlerThread("encoder").apply { start() }
        c.setCallback(object : MediaCodec.Callback() {
            override fun onInputBufferAvailable(c: MediaCodec, index: Int) {}

            override fun onOutputBufferAvailable(c: MediaCodec, index: Int, info: MediaCodec.BufferInfo) {
                attempt {
                    if (encoding && codec === c && info.size > 0) c.getOutputBuffer(index)?.let { Host.unit(it, info.offset, info.size, info.flags) }
                }
                attempt { c.releaseOutputBuffer(index, false) }
            }

            override fun onOutputFormatChanged(c: MediaCodec, format: MediaFormat) {}

            override fun onError(c: MediaCodec, e: MediaCodec.CodecException) {
                android.util.Log.e("RemoteDesk", "the encoder", e)
            }
        }, Handler(thread.looper))
        output = thread
        c.configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        val s = c.createInputSurface()
        codec = c
        surface = s
        rates = bitrates
        paused = false
        encoding = true
        c.start()
        display?.resize(w, h, dpi)
        display?.surface = s
        return (rate.toLong() shl 56) or (w.toLong() shl 32) or h.toLong()
    }

    @Synchronized
    fun videoStop() {
        val c = codec ?: return
        encoding = false
        display?.surface = null
        attempt { c.stop() }
        output?.quitSafely()
        output?.join()
        output = null
        c.release()
        surface?.release()
        codec = null
        surface = null
        rates = null
    }

    /**
     * Nobody takes the video of the host: the display lets go of the encoder, which is told to rest, and the screen is composed for nothing
     * else; on - it takes it again, and a key frame is asked for, as the viewer that comes back needs one.
     */
    @Synchronized
    fun videoPause(on: Boolean) {
        val c = codec ?: return
        paused = on
        attempt { c.setParameters(Bundle().apply { putInt(MediaCodec.PARAMETER_KEY_SUSPEND, if (on) 1 else 0) }) }
        display?.surface = if (on) null else surface
        if (!on) keyFrame()
    }

    /** A key frame: at once on a screen that moves, and on one that stands still, by a new frame the display is made to send. */
    fun keyFrame() {
        val c = codec ?: return
        if (paused) return // the resume asks again
        c.setParameters(Bundle().apply { putInt(MediaCodec.PARAMETER_KEY_REQUEST_SYNC_FRAME, 0) })
        // saving sends a still screen once in a second or two: a viewer that joins would wait for it. Taking the surface off the display and
        // putting it back makes the display send its picture to it again
        val s = surface
        if (level > 0 && s != null) {
            display?.surface = null
            display?.surface = s
        }
    }

    /** The encoder is asked for the bitrate, as much of it as it takes, and as saving lets. */
    fun bitrate(bitrate: Int) {
        val bits = rates?.clamp(minOf(bitrate, bitCap(level))) ?: minOf(bitrate, bitCap(level))
        codec?.setParameters(Bundle().apply { putInt(MediaCodec.PARAMETER_KEY_VIDEO_BITRATE, bits) })
    }

    // ── the sound: what the apps of the phone play, as they let it be captured ──

    private var record: AudioRecord? = null
    private var recording: Thread? = null
    @Volatile private var hearing = false

    @Synchronized
    fun soundStart(): Boolean {
        soundStop()
        val p = projection ?: return false
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) return false
        val config = AudioPlaybackCaptureConfiguration.Builder(p)
            .addMatchingUsage(AudioAttributes.USAGE_MEDIA)
            .addMatchingUsage(AudioAttributes.USAGE_GAME)
            .addMatchingUsage(AudioAttributes.USAGE_UNKNOWN)
            .build()
        val format = AudioFormat.Builder().setEncoding(AudioFormat.ENCODING_PCM_16BIT).setSampleRate(48_000).setChannelMask(AudioFormat.CHANNEL_IN_STEREO).build()
        val piece = 48_000 * 2 * 2 / 50 // 20 ms
        val r = AudioRecord.Builder()
            .setAudioFormat(format)
            .setBufferSizeInBytes(maxOf(piece * 4, AudioRecord.getMinBufferSize(48_000, AudioFormat.CHANNEL_IN_STEREO, AudioFormat.ENCODING_PCM_16BIT)))
            .setAudioPlaybackCaptureConfig(config)
            .build()
        try {
            r.startRecording()
        } catch (e: Throwable) {
            r.release() // not left holding the capture
            throw e
        }
        record = r
        hearing = true
        recording = Thread({
            val buffer = ByteBuffer.allocateDirect(piece)
            while (hearing) {
                val n = r.read(buffer, piece, AudioRecord.READ_BLOCKING)
                if (n < 0) break
                if (n > 0) Host.sound(buffer, n)
                buffer.clear()
            }
        }, "sound").apply { start() }
        return true
    }

    // ── the marks of the viewers: their images in a window over the other apps, the touches going through it ──

    private var overlay: FrameLayout? = null
    /** On the main thread: the image of each stroke, by number. */
    private val marks = HashMap<Int, ImageView>()
    /** On the thread of the marks of the host: two bitmaps of each stroke in turn - one is shown while the other is filled. */
    private val filling = HashMap<Int, Array<Bitmap?>>()
    private val turnOf = HashMap<Int, Int>()
    private val nextMark = AtomicInteger(1)

    fun markNew(): Int = if (Settings.canDrawOverlays(this)) nextMark.getAndIncrement() else -1

    fun markShow(id: Int, x: Int, y: Int, width: Int, height: Int, pixels: ByteBuffer, alpha: Float) {
        if (width <= 0 || height <= 0) return
        val pair = filling.getOrPut(id) { arrayOfNulls(2) }
        val turn = turnOf[id] ?: 0
        turnOf[id] = turn xor 1
        var bitmap = pair[turn]
        if (bitmap == null || bitmap.width != width || bitmap.height != height) {
            bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
            pair[turn] = bitmap
        }
        pixels.rewind()
        bitmap.copyPixelsFromBuffer(pixels) // the memory of the host is its own again after this call
        val shown: Bitmap = bitmap
        main.post {
            val o = overlay() ?: return@post
            val v = marks.getOrPut(id) { ImageView(this).also { o.addView(it, FrameLayout.LayoutParams(width, height)) } }
            if (v.layoutParams.width != width || v.layoutParams.height != height) v.layoutParams = FrameLayout.LayoutParams(width, height)
            v.setImageBitmap(shown)
            v.translationX = x.toFloat()
            v.translationY = y.toFloat()
            v.alpha = alpha
        }
    }

    fun markFade(id: Int, alpha: Float) {
        main.post { marks[id]?.alpha = alpha }
    }

    fun markGone(id: Int) {
        filling.remove(id)
        turnOf.remove(id)
        main.post {
            marks.remove(id)?.let { overlay?.removeView(it) }
            if (marks.isEmpty()) overlayGone()
        }
    }

    /** The window over the other apps, made the first time: all the screen, the touches going through. */
    private fun overlay(): FrameLayout? {
        overlay?.let { return it }
        if (!Settings.canDrawOverlays(this)) return null
        val o = FrameLayout(this)
        val p = WindowManager.LayoutParams(
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
            PixelFormat.TRANSLUCENT,
        )
        p.gravity = Gravity.TOP or Gravity.START
        // Android 12 lets the touches through a window of another app only when it is this clear at least
        p.alpha = 0.8f
        p.layoutInDisplayCutoutMode =
            if (Build.VERSION.SDK_INT >= 30) WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS else WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        if (Build.VERSION.SDK_INT >= 30) p.fitInsetsTypes = 0
        return try {
            getSystemService(WindowManager::class.java).addView(o, p)
            overlay = o
            o
        } catch (e: RuntimeException) {
            null
        }
    }

    private fun overlayGone() {
        val o = overlay ?: return
        overlay = null
        marks.clear()
        attempt { getSystemService(WindowManager::class.java).removeView(o) }
    }

    // ── the microphone of the page, on the speaker ──

    private var player: android.media.AudioTrack? = null

    @Synchronized
    fun micStart(rate: Int): Boolean {
        micStop()
        val format = AudioFormat.Builder().setEncoding(AudioFormat.ENCODING_PCM_16BIT).setSampleRate(rate).setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build()
        val attributes = AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build()
        val least = android.media.AudioTrack.getMinBufferSize(rate, AudioFormat.CHANNEL_OUT_STEREO, AudioFormat.ENCODING_PCM_16BIT)
        val track = android.media.AudioTrack.Builder()
            .setAudioAttributes(attributes)
            .setAudioFormat(format)
            .setBufferSizeInBytes(maxOf(least, rate * 4 / 5)) // 200 ms
            .setTransferMode(android.media.AudioTrack.MODE_STREAM)
            .build()
        track.play()
        player = track
        return true
    }

    /** Waits while the buffer of the player is full: the host writes no faster than it plays. */
    fun micWrite(buffer: ByteBuffer, size: Int) {
        player?.write(buffer, size, android.media.AudioTrack.WRITE_BLOCKING)
    }

    @Synchronized
    fun micStop() {
        val track = player ?: return
        player = null
        attempt { track.stop() }
        track.release()
    }

    @Synchronized
    fun soundStop() {
        val r = record ?: return
        hearing = false
        attempt { r.stop() }
        recording?.join()
        recording = null
        r.release()
        record = null
    }
}

/**
 * The video encoders of the phone, looked for once: the hardware encoder of each codec that takes a surface. H.265 only when the phone has
 * one in hardware ( its software encoder is too slow for a screen ); H.264 falls back to a software one.
 */
object Encoders {
    const val H264 = 0
    const val H265 = 1
    private val mimes = arrayOf(MediaFormat.MIMETYPE_VIDEO_AVC, MediaFormat.MIMETYPE_VIDEO_HEVC)
    private var found: Array<MediaCodecInfo?>? = null

    fun mime(kind: Int): String = mimes[if (kind == H265) H265 else H264]

    /** The encoder for `kind`; null - the phone has none ( of H.265 - none in hardware ). */
    @Synchronized
    fun of(kind: Int): MediaCodecInfo? {
        val all = found ?: probe().also { found = it }
        return all[if (kind == H265) H265 else H264]
    }

    private fun probe(): Array<MediaCodecInfo?> {
        val encoders = runCatching { MediaCodecList(MediaCodecList.REGULAR_CODECS).codecInfos.filter { it.isEncoder } }.getOrDefault(emptyList())
        return Array(mimes.size) { kind ->
            val usable = encoders.filter { info ->
                info.supportedTypes.any { it.equals(mimes[kind], ignoreCase = true) } &&
                    runCatching { info.getCapabilitiesForType(mimes[kind]).colorFormats.contains(MediaCodecInfo.CodecCapabilities.COLOR_FormatSurface) }.getOrDefault(false)
            }
            usable.firstOrNull { it.isHardwareAccelerated } ?: if (kind == H264) usable.firstOrNull() else null
        }
    }

    /** What the host is told of the encoders: the codecs there are, and the bitrates each takes. */
    fun tell() {
        for (kind in intArrayOf(H264, H265)) {
            val info = of(kind) ?: continue
            val range = runCatching { info.getCapabilitiesForType(mime(kind)).videoCapabilities?.bitrateRange }.getOrNull() ?: continue
            Host.encoder(kind, range.lower, range.upper)
        }
    }
}
