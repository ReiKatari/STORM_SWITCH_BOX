package com.storm.switchbox

import android.Manifest
import android.app.ActivityManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Environment
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.util.Log
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

class StormBackgroundService : Service() {

    companion object {
        private const val TAG = "StormBackgroundService"
        private const val CH_ID = "storm_bg_tasks"
        private const val NOTIF_ID = 41001
        private const val ACT_PAUSE = "com.storm.switchbox.PAUSE"
        private const val ACT_RESUME = "com.storm.switchbox.RESUME"
        private const val ACT_CANCEL = "com.storm.switchbox.CANCEL"
        private const val ACT_STOP = "com.storm.switchbox.STOP"
        private const val ACTIVE_POLL_MS = 2_000L
        private const val IDLE_POLL_MS = 10_000L
        private const val IDLE_STOP_MS = 15_000L

        private val runningFlag = AtomicBoolean(false)

        val isRunning: Boolean
            get() = runningFlag.get()

        fun startIfNeeded(context: Context) {
            if (!runningFlag.compareAndSet(false, true)) return
            val appCtx = context.applicationContext ?: context
            val intent = Intent(appCtx, StormBackgroundService::class.java)
            val launched = runCatching {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    appCtx.startForegroundService(intent)
                } else {
                    appCtx.startService(intent)
                }
            }
            if (launched.isFailure) {
                runningFlag.set(false)
                Log.w(TAG, "Failed to start foreground service", launched.exceptionOrNull())
            }
        }
    }

    private val handler = Handler(Looper.getMainLooper())
    private val bootstrapExecutor = Executors.newSingleThreadExecutor()
    private val workerExecutor = Executors.newSingleThreadExecutor()
    private val bootstrapping = AtomicBoolean(false)
    private var wakeLock: PowerManager.WakeLock? = null
    private var wifiLock: WifiManager.WifiLock? = null
    private var idleSinceMs: Long = 0L
    private var lastNotifText: String = ""

    private fun resolveServiceDataDir(): File {
        val hasAccess = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            Environment.isExternalStorageManager()
        } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED &&
                checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
        } else {
            true
        }
        if (hasAccess) {
            val ext = File(Environment.getExternalStorageDirectory(), "STORM SWITCH BOX")
            val writable = runCatching {
                if (!ext.exists() && !ext.mkdirs()) return@runCatching false
                val probe = File(ext, ".storm_svc_probe_${System.nanoTime()}")
                probe.writeText("ok", Charsets.UTF_8)
                probe.delete()
                true
            }.getOrDefault(false)
            if (writable) return ext
        }
        return File(filesDir, "storm_switch_box").apply { mkdirs() }
    }

    private fun isLowRamOr32Bit(): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return true
        if (Build.SUPPORTED_64_BIT_ABIS.isEmpty()) return true
        val am = getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager ?: return false
        return am.isLowRamDevice || am.memoryClass <= 128
    }

    private fun bootstrapCoreIfColdRestart() {
        val alreadyRunning = runCatching { RustCore.isServerRunning() }.getOrDefault(false)
        if (alreadyRunning) return
        if (!bootstrapping.compareAndSet(false, true)) return
        bootstrapExecutor.execute {
            try {
                AndroidSecretStore.init(applicationContext)
                RustCore.setSecretsDir(AndroidSecretStore.getSecretsDir())
                RustCore.setLowRamMode(isLowRamOr32Bit())
                val dataDir = resolveServiceDataDir()
                RustCore.startServer(dataDir.absolutePath, StormAndroidL10n.detectOsLang())
                val seedFile = File(dataDir, "rutracker_seeding_state.json")
                if (seedFile.isFile && seedFile.length() > 4L) {
                    AndroidTorrentEngine.ensureStarted(dataDir)
                }
            } catch (err: Throwable) {
                Log.e(TAG, "Cold START_STICKY RustCore bootstrap failed", err)
            } finally {
                bootstrapping.set(false)
            }
        }
    }

    private val poller = object : Runnable {
        override fun run() {
            if (bootstrapping.get()) {
                idleSinceMs = 0L
                handler.postDelayed(this, ACTIVE_POLL_MS)
                return
            }
            workerExecutor.execute {
                val rustCount = runCatching { RustCore.getActiveTaskCount() }.getOrDefault(0)
                val torrentCount = AndroidTorrentEngine.activeCount()
                val activeCount = maxOf(rustCount, torrentCount)
                val label = if (activeCount > 0) {
                    runCatching { RustCore.getActiveTaskLabel() }.getOrDefault("")
                        .ifBlank { if (torrentCount > 0) "BitTorrent" else "" }
                } else {
                    ""
                }
                handler.post {
                    if (!runningFlag.get()) return@post
                    if (activeCount > 0) {
                        idleSinceMs = 0L
                        ensureLocksHeld()
                        updateNotificationIfChanged(StormAndroidL10n.bgActive(count = activeCount, label = label))
                        handler.postDelayed(this, ACTIVE_POLL_MS)
                        return@post
                    }
                    releaseLocks()
                    val now = SystemClock.elapsedRealtime()
                    if (idleSinceMs == 0L) {
                        idleSinceMs = now
                    }
                    val idleElapsed = now - idleSinceMs
                    if (idleElapsed >= IDLE_STOP_MS) {
                        runningFlag.set(false)
                        stopForegroundCompat()
                        stopSelf()
                        return@post
                    }
                    updateNotificationIfChanged(StormAndroidL10n.bgReady())
                    val nextDelay = minOf(IDLE_POLL_MS, IDLE_STOP_MS - idleElapsed).coerceAtLeast(1_000L)
                    handler.postDelayed(this, nextDelay)
                }
            }
        }
    }

    override fun onCreate() {
        super.onCreate()
        runningFlag.set(true)
        createChannel()
        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "STORM:SwitchBoxBg").apply {
            setReferenceCounted(false)
        }
        val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
        @Suppress("DEPRECATION")
        val wifiMode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            WifiManager.WIFI_MODE_FULL_LOW_LATENCY
        } else {
            WifiManager.WIFI_MODE_FULL_HIGH_PERF
        }
        wifiLock = wm.createWifiLock(wifiMode, "STORM:SwitchBoxWifi").apply {
            setReferenceCounted(false)
        }
        val initText = StormAndroidL10n.bgRunning()
        lastNotifText = initText
        startForeground(NOTIF_ID, buildNotification(initText))
        bootstrapCoreIfColdRestart()
        handler.post(poller)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        runningFlag.set(true)
        bootstrapCoreIfColdRestart()
        when (intent?.action) {
            ACT_PAUSE -> {
                workerExecutor.execute {
                    runCatching { RustCore.pauseAllTasks() }
                    AndroidTorrentEngine.action("pause_all", "")
                }
            }
            ACT_RESUME -> {
                idleSinceMs = 0L
                workerExecutor.execute {
                    runCatching { RustCore.startAllTasks() }
                    AndroidTorrentEngine.action("resume_all", "")
                }
                handler.removeCallbacks(poller)
                handler.post(poller)
            }
            ACT_CANCEL -> {
                workerExecutor.execute {
                    runCatching { RustCore.cancelAllTasks() }
                    AndroidTorrentEngine.action("pause_all", "")
                }
            }
            ACT_STOP -> {
                workerExecutor.execute {
                    runCatching { RustCore.stopServers() }
                }
                releaseLocks()
                runningFlag.set(false)
                stopForegroundCompat()
                stopSelf()
                return START_NOT_STICKY
            }
        }
        return START_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        Log.w(TAG, "Foreground service timeout received (startId=$startId, fgsType=$fgsType); pausing and stopping cleanly")
        runCatching { RustCore.pauseAllTasks() }
        AndroidTorrentEngine.action("pause_all", "")
        handler.removeCallbacks(poller)
        releaseLocks()
        runningFlag.set(false)
        stopForegroundCompat()
        stopSelf(startId)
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
            .setSmallIcon(R.drawable.ic_stat_storm)
            .setContentIntent(openPi)
            .setOngoing(true)
            .addAction(0, StormAndroidL10n.pause(), pausePi)
            .addAction(0, StormAndroidL10n.resume(), resumePi)
            .addAction(0, StormAndroidL10n.stop(), cancelPi)
            .build()
    }

    override fun onDestroy() {
        runningFlag.set(false)
        handler.removeCallbacks(poller)
        bootstrapExecutor.shutdown()
        workerExecutor.shutdown()
        releaseLocks()
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null
}
