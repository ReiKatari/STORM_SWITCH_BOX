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

class StormBackgroundService : Service() {

    companion object {
        private const val CH_ID = "storm_bg_tasks"
        private const val NOTIF_ID = 41001
        private const val ACT_PAUSE = "com.storm.switchbox.PAUSE"
        private const val ACT_RESUME = "com.storm.switchbox.RESUME"
        private const val ACT_CANCEL = "com.storm.switchbox.CANCEL"
        private const val ACT_STOP = "com.storm.switchbox.STOP"
    }

    private val handler = Handler(Looper.getMainLooper())
    private var wakeLock: PowerManager.WakeLock? = null
    private var wifiLock: WifiManager.WifiLock? = null

    private val poller = object : Runnable {
        override fun run() {
            val count = runCatching { RustCore.getActiveTaskCount() }.getOrDefault(0)
            val label = runCatching { RustCore.getActiveTaskLabel() }.getOrDefault("")
            val text = if (count > 0) StormAndroidL10n.bgActive(count = count, label = label) else StormAndroidL10n.bgReady()
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            nm.notify(NOTIF_ID, buildNotification(text))
            handler.postDelayed(this, 1500)
        }
    }

    override fun onCreate() {
        super.onCreate()
        createChannel()
        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "STORM:SwitchBoxBg").apply {
            setReferenceCounted(false)
            acquire(6 * 60 * 60 * 1000L)
        }
        val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
        wifiLock = wm.createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "STORM:SwitchBoxWifi").apply {
            setReferenceCounted(false)
            acquire()
        }
        startForeground(NOTIF_ID, buildNotification(StormAndroidL10n.bgRunning()))
        handler.post(poller)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACT_PAUSE -> runCatching { RustCore.pauseAllTasks() }
            ACT_RESUME -> runCatching { RustCore.startAllTasks() }
            ACT_CANCEL -> runCatching { RustCore.cancelAllTasks() }
            ACT_STOP -> {
                runCatching { RustCore.stopServers() }
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
                    stopForeground(STOP_FOREGROUND_REMOVE)
                } else {
                    @Suppress("DEPRECATION")
                    stopForeground(true)
                }
                stopSelf()
            }
        }
        return START_STICKY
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
        handler.removeCallbacks(poller)
        runCatching { wakeLock?.release() }
        runCatching { wifiLock?.release() }
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null
}
