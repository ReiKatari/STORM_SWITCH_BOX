package com.storm.switchbox

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock

class StormBackgroundService : Service() {

    companion object {
        private const val CH_ID = "storm_bg_tasks"
        private const val NOTIF_ID = 41001
        private const val ACT_PAUSE = "com.storm.switchbox.PAUSE"
        private const val ACT_RESUME = "com.storm.switchbox.RESUME"
        private const val ACT_CANCEL = "com.storm.switchbox.CANCEL"
        private const val ACT_STOP = "com.storm.switchbox.STOP"
        private const val ACTIVE_POLL_MS = 2_000L
        private const val IDLE_POLL_MS = 10_000L
        private const val IDLE_STOP_MS = 15_000L

        @Volatile
        var isRunning: Boolean = false
            private set

        fun startIfNeeded(context: Context) {
            if (isRunning) return
            val appCtx = context.applicationContext ?: context
            val intent = Intent(appCtx, StormBackgroundService::class.java)
            runCatching {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    appCtx.startForegroundService(intent)
                } else {
                    appCtx.startService(intent)
                }
            }
        }
    }

    private val handler = Handler(Looper.getMainLooper())
    private var wakeLock: PowerManager.WakeLock? = null
    private var wifiLock: WifiManager.WifiLock? = null
    private var idleSinceMs: Long = 0L
    private var lastNotifText: String = ""

    private val poller = object : Runnable {
        override fun run() {
            val rustCount = runCatching { RustCore.getActiveTaskCount() }.getOrDefault(0)
            val torrentCount = AndroidTorrentEngine.activeCount()
            val activeCount = maxOf(rustCount, torrentCount)
            if (activeCount > 0) {
                idleSinceMs = 0L
                ensureLocksHeld()
                val label = runCatching { RustCore.getActiveTaskLabel() }.getOrDefault("")
                    .ifBlank { if (torrentCount > 0) "BitTorrent" else "" }
                updateNotificationIfChanged(StormAndroidL10n.bgActive(count = activeCount, label = label))
                handler.postDelayed(this, ACTIVE_POLL_MS)
                return
            }

            releaseLocks()
            val now = SystemClock.elapsedRealtime()
            if (idleSinceMs == 0L) {
                idleSinceMs = now
            }
            val idleElapsed = now - idleSinceMs
            if (idleElapsed >= IDLE_STOP_MS) {
                stopForegroundCompat()
                stopSelf()
                return
            }
            updateNotificationIfChanged(StormAndroidL10n.bgReady())
            val nextDelay = minOf(IDLE_POLL_MS, IDLE_STOP_MS - idleElapsed).coerceAtLeast(1_000L)
            handler.postDelayed(this, nextDelay)
        }
    }

    override fun onCreate() {
        super.onCreate()
        isRunning = true
        createChannel()
        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "STORM:SwitchBoxBg").apply {
            setReferenceCounted(false)
        }
        val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
        wifiLock = wm.createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "STORM:SwitchBoxWifi").apply {
            setReferenceCounted(false)
        }
        val initText = StormAndroidL10n.bgRunning()
        lastNotifText = initText
        startForeground(NOTIF_ID, buildNotification(initText))
        handler.post(poller)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACT_PAUSE -> {
                runCatching { RustCore.pauseAllTasks() }
                AndroidTorrentEngine.action("pause_all", "")
            }
            ACT_RESUME -> {
                idleSinceMs = 0L
                runCatching { RustCore.startAllTasks() }
                AndroidTorrentEngine.action("resume_all", "")
                handler.removeCallbacks(poller)
                handler.post(poller)
            }
            ACT_CANCEL -> {
                runCatching { RustCore.cancelAllTasks() }
                AndroidTorrentEngine.action("pause_all", "")
            }
            ACT_STOP -> {
                runCatching { RustCore.stopServers() }
                releaseLocks()
                stopForegroundCompat()
                stopSelf()
            }
        }
        return START_STICKY
    }

    private fun ensureLocksHeld() {
        runCatching {
            val wl = wakeLock
            if (wl != null && !wl.isHeld) {
                wl.acquire(6 * 60 * 60 * 1000L)
            }
        }
        runCatching {
            val wfl = wifiLock
            if (wfl != null && !wfl.isHeld) {
                wfl.acquire()
            }
        }
    }

    private fun releaseLocks() {
        runCatching {
            val wl = wakeLock
            if (wl != null && wl.isHeld) {
                wl.release()
            }
        }
        runCatching {
            val wfl = wifiLock
            if (wfl != null && wfl.isHeld) {
                wfl.release()
            }
        }
    }

    private fun updateNotificationIfChanged(text: String) {
        if (text == lastNotifText) return
        lastNotifText = text
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        nm.notify(NOTIF_ID, buildNotification(text))
    }

    private fun stopForegroundCompat() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            stopForeground(STOP_FOREGROUND_REMOVE)
        } else {
            @Suppress("DEPRECATION")
            stopForeground(true)
        }
    }

    private fun createChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val ch = NotificationChannel(CH_ID, StormAndroidL10n.bgChannel(), NotificationManager.IMPORTANCE_LOW)
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            nm.createNotificationChannel(ch)
        }
    }

    private fun buildNotification(text: String): Notification {
        val piFlags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            PendingIntent.FLAG_IMMUTABLE
        } else {
            0
        }
        val openPi = PendingIntent.getActivity(
            this, 0, Intent(this, MainActivity::class.java),
            piFlags or PendingIntent.FLAG_UPDATE_CURRENT
        )
        val pausePi = PendingIntent.getService(this, 1, Intent(this, StormBackgroundService::class.java).setAction(ACT_PAUSE), piFlags)
        val resumePi = PendingIntent.getService(this, 2, Intent(this, StormBackgroundService::class.java).setAction(ACT_RESUME), piFlags)
        val cancelPi = PendingIntent.getService(this, 3, Intent(this, StormBackgroundService::class.java).setAction(ACT_CANCEL), piFlags)
        val b = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CH_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(this)
        }
        return b.setContentTitle("STORM SWITCH BOX")
            .setContentText(text)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentIntent(openPi)
            .setOngoing(true)
            .addAction(0, StormAndroidL10n.pause(), pausePi)
            .addAction(0, StormAndroidL10n.resume(), resumePi)
            .addAction(0, StormAndroidL10n.stop(), cancelPi)
            .build()
    }

    override fun onDestroy() {
        isRunning = false
        handler.removeCallbacks(poller)
        releaseLocks()
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null
}
