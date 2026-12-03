package com.storm.switchbox

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.os.SystemClock
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList

/**
 * Foreground-сервис и процесс-глобальный менеджер фоновых задач для STORM SWITCH BOX (Android).
 * Обеспечивает непрерывную работу локальной пакетной очереди, загрузок/сборок RuTracker,
 * BitTorrent-раздач, DBI HTTP-сервера и обновлений APK при переключении в другие приложения.
 */
class StormBackgroundService : Service() {

    private var wakeLock: PowerManager.WakeLock? = null
    private var wifiLock: WifiManager.WifiLock? = null

    override fun onCreate() {
        super.onCreate()
        activeServiceRef = this
        isServiceRunning = true
        ensureNotificationChannels(applicationContext)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        ensureNotificationChannels(applicationContext)

        when (intent?.action) {
            ACTION_PAUSE_ALL -> handlePauseAllAction(applicationContext)
            ACTION_RESUME_ALL -> handleResumeAllAction(applicationContext)
            ACTION_CANCEL_ALL -> handleCancelAllAction(applicationContext)
            ACTION_STOP_SERVERS -> handleStopServersAction(applicationContext)
        }

        val snapshot = captureWorkSnapshot()
        val notif = buildForegroundNotification(applicationContext, snapshot)
        promoteToForeground(notif, snapshot)

        if (!hasActiveWork(snapshot)) {
            stopServiceCleanly()
            return START_NOT_STICKY
        }

        updateLocks(snapshot)
        lastNotificationPostMs = SystemClock.uptimeMillis()
        lastNotificationFingerprint = snapshotFingerprint(snapshot)
        return START_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        try {
            MainActivity.persistBgTasksToDiskStatic(applicationContext)
            RuTrackerCloudEngine.flushSeedingStateSync()
        } catch (_: Throwable) {}
        releaseAllLocks()
        stopServiceCleanly()
    }

    override fun onTaskRemoved(rootIntent: Intent?) {
        super.onTaskRemoved(rootIntent)
        try {
            MainActivity.persistBgTasksToDiskStatic(applicationContext)
            RuTrackerCloudEngine.flushSeedingStateSync()
        } catch (_: Throwable) {}
        if (!hasAnyActiveWork()) {
            stopServiceCleanly()
        }
    }

    override fun onDestroy() {
        releaseAllLocks()
        isServiceRunning = false
        if (activeServiceRef === this) {
            activeServiceRef = null
        }
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private fun promoteToForeground(notification: Notification, snapshot: WorkSnapshot) {
        try {
            if (Build.VERSION.SDK_INT >= 34) {
                val fgsType = if (snapshot.queueRunning &&
                    snapshot.runningBgCount == 0 &&
                    snapshot.activeSeedingCount == 0 &&
                    !snapshot.dbiRunning &&
                    !snapshot.apkDownloading
                ) {
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
                } else {
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC or ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
                }
                startForeground(NOTIF_ID, notification, fgsType)
            } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                startForeground(NOTIF_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
            } else {
                startForeground(NOTIF_ID, notification)
            }
        } catch (_: Throwable) {
            try {
                if (Build.VERSION.SDK_INT >= 34) {
                    startForeground(NOTIF_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
                } else {
                    startForeground(NOTIF_ID, notification)
                }
            } catch (_: Throwable) {}
        }
    }

    internal fun refreshLocksAndNotification(snapshot: WorkSnapshot, forceUpdate: Boolean) {
        updateLocks(snapshot)
        val fp = snapshotFingerprint(snapshot)
        val nowMs = SystemClock.uptimeMillis()
        val pct = activeProgressPercent(snapshot)
        if (shouldEmitNotificationUpdate(nowMs, lastNotificationPostMs, fp, lastNotificationFingerprint, pct, forceUpdate)) {
            lastNotificationPostMs = nowMs
            lastNotificationFingerprint = fp
            postNotificationDirectly(applicationContext, snapshot)
        }
    }

    internal fun stopServiceCleanly() {
        releaseAllLocks()
        try {
            val nm = applicationContext.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager
            nm?.cancel(NOTIF_ID)
        } catch (_: Throwable) {}
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
                stopForeground(STOP_FOREGROUND_REMOVE)
            } else {
                @Suppress("DEPRECATION")
                stopForeground(true)
            }
        } catch (_: Throwable) {}
        isServiceRunning = false
        lastNotificationFingerprint = ""
        try { stopSelf() } catch (_: Throwable) {}
    }

    private fun updateLocks(snapshot: WorkSnapshot) {
        if (hasCpuWakeWork(snapshot)) {
            try {
                if (wakeLock == null) {
                    val pm = applicationContext.getSystemService(Context.POWER_SERVICE) as? PowerManager
                    wakeLock = pm?.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "StormSwitchBox:BgServiceWakeLock")?.apply {
                        setReferenceCounted(false)
                    }
                }
                if (wakeLock?.isHeld != true) {
                    wakeLock?.acquire(12L * 3600L * 1000L)
                }
            } catch (_: Throwable) {}
        } else {
            try {
                if (wakeLock?.isHeld == true) wakeLock?.release()
            } catch (_: Throwable) {}
        }

        if (hasNetworkWork(snapshot)) {
            try {
                if (wifiLock == null) {
                    val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager
                    @Suppress("DEPRECATION")
                    val mode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                        WifiManager.WIFI_MODE_FULL_LOW_LATENCY
                    } else {
                        WifiManager.WIFI_MODE_FULL_HIGH_PERF
                    }
                    wifiLock = wm?.createWifiLock(mode, "StormSwitchBox:BgServiceWifiLock")?.apply {
                        setReferenceCounted(false)
                    }
                }
                if (wifiLock?.isHeld != true) {
                    wifiLock?.acquire()
                }
            } catch (_: Throwable) {}
        } else {
            try {
                if (wifiLock?.isHeld == true) wifiLock?.release()
            } catch (_: Throwable) {}
        }
    }

    private fun releaseAllLocks() {
        try {
            if (wakeLock?.isHeld == true) wakeLock?.release()
        } catch (_: Throwable) {}
        try {
            if (wifiLock?.isHeld == true) wifiLock?.release()
        } catch (_: Throwable) {}
    }

    companion object {
        const val ACTION_SYNC_STATE = "com.storm.switchbox.action.SYNC_STATE"
        const val ACTION_PAUSE_ALL = "com.storm.switchbox.action.PAUSE_ALL"
        const val ACTION_RESUME_ALL = "com.storm.switchbox.action.RESUME_ALL"
        const val ACTION_CANCEL_ALL = "com.storm.switchbox.action.CANCEL_ALL"
        const val ACTION_STOP_SERVERS = "com.storm.switchbox.action.STOP_SERVERS"

        const val NOTIF_CHANNEL_ID = "storm_bg_tasks"
        const val NOTIF_DONE_CHANNEL_ID = "storm_bg_done"
        const val NOTIF_ID = 7001
        const val NOTIF_DONE_ID = 7002
        const val NOTIF_THROTTLE_MS = 450L

        val queuedFiles = CopyOnWriteArrayList<File>()
        val appLogLines = CopyOnWriteArrayList<String>()

        @Volatile var isQueueRunning: Boolean = false
        @Volatile var cancelQueueRequested: Boolean = false
        @Volatile var activeQueueThread: Thread? = null
        @Volatile var queueProgressPct: Int = 0
        @Volatile var queueCurrentTitle: String = ""
        @Volatile var queueStatusText: String = ""

        @Volatile var dbiServer: RuTrackerCloudEngine.DbiHttpServer? = null
        @Volatile var dbiServerRunning: Boolean = false

        @Volatile var isApkUpdateDownloading: Boolean = false
        @Volatile var apkUpdateProgressPct: Int = 0
        @Volatile var apkUpdateTitle: String = ""

        @Volatile var isAppInForeground: Boolean = false
        @Volatile var currentLangCode: String = "ru"
        @Volatile var isServiceRunning: Boolean = false

        @Volatile private var activeServiceRef: StormBackgroundService? = null
        @Volatile private var lastNotificationPostMs: Long = 0L
        @Volatile private var lastNotificationFingerprint: String = ""

        data class WorkSnapshot(
            val queueRunning: Boolean = false,
            val queueProgressPct: Int = 0,
            val queueTitle: String = "",
            val queueStatus: String = "",
            val runningBgCount: Int = 0,
            val pausedBgCount: Int = 0,
            val primaryBgTitle: String = "",
            val primaryBgStage: String = "",
            val primaryBgDetail: String = "",
            val primaryBgPct: Int = 0,
            val activeSeedingCount: Int = 0,
            val totalSeedingCount: Int = 0,
            val dbiRunning: Boolean = false,
            val apkDownloading: Boolean = false,
            val apkPct: Int = 0,
            val apkTitle: String = ""
        )

        data class NotificationSummary(
            val title: String,
            val content: String,
            val progressPct: Int,
            val showProgress: Boolean,
            val ongoing: Boolean,
            val showPauseAction: Boolean = false,
            val showResumeAction: Boolean = false,
            val showCancelAction: Boolean = false,
            val showStopServersAction: Boolean = false
        )

        fun captureWorkSnapshot(): WorkSnapshot {
            val activeBg = MainActivity.bgPipelineTasks.filter {
                it.state == MainActivity.BgTaskState.RUNNING || it.state == MainActivity.BgTaskState.PAUSED
            }
            val runningBg = activeBg.filter { it.state == MainActivity.BgTaskState.RUNNING }
            val pausedBg = activeBg.filter { it.state == MainActivity.BgTaskState.PAUSED }
            val primaryBg = runningBg.firstOrNull() ?: pausedBg.firstOrNull()

            val seedAll = RuTrackerCloudEngine.seedingEntries.toList()
            val activeSeeds = seedAll.count { !it.isPaused }

            return WorkSnapshot(
                queueRunning = isQueueRunning,
                queueProgressPct = queueProgressPct,
                queueTitle = queueCurrentTitle,
                queueStatus = queueStatusText,
                runningBgCount = runningBg.size,
                pausedBgCount = pausedBg.size,
                primaryBgTitle = primaryBg?.title.orEmpty(),
                primaryBgStage = primaryBg?.stageTitle.orEmpty(),
                primaryBgDetail = primaryBg?.detailText.orEmpty(),
                primaryBgPct = primaryBg?.progressPct ?: 0,
                activeSeedingCount = activeSeeds,
                totalSeedingCount = seedAll.size,
                dbiRunning = dbiServerRunning,
                apkDownloading = isApkUpdateDownloading,
                apkPct = apkUpdateProgressPct,
                apkTitle = apkUpdateTitle
            )
        }

        fun hasActiveWork(s: WorkSnapshot): Boolean {
            return s.queueRunning ||
                s.runningBgCount > 0 ||
                s.pausedBgCount > 0 ||
                s.activeSeedingCount > 0 ||
                s.dbiRunning ||
                s.apkDownloading
        }

        fun hasCpuWakeWork(s: WorkSnapshot): Boolean {
            return s.queueRunning ||
                s.runningBgCount > 0 ||
                s.activeSeedingCount > 0 ||
                s.dbiRunning ||
                s.apkDownloading
        }

        fun hasNetworkWork(s: WorkSnapshot): Boolean {
            return s.runningBgCount > 0 ||
                s.activeSeedingCount > 0 ||
                s.dbiRunning ||
                s.apkDownloading
        }

        fun hasAnyActiveWork(): Boolean = hasActiveWork(captureWorkSnapshot())

        fun activeProgressPercent(s: WorkSnapshot): Int = when {
            s.queueRunning -> s.queueProgressPct.coerceIn(0, 100)
            s.runningBgCount > 0 || s.pausedBgCount > 0 -> s.primaryBgPct.coerceIn(0, 100)
            s.apkDownloading -> s.apkPct.coerceIn(0, 100)
            else -> 0
        }

        fun snapshotFingerprint(s: WorkSnapshot): String {
            return "${s.queueRunning}|${s.queueTitle}|${s.queueStatus}|" +
                "${s.runningBgCount}|${s.pausedBgCount}|${s.primaryBgTitle}|${s.primaryBgStage}|" +
                "${s.activeSeedingCount}/${s.totalSeedingCount}|${s.dbiRunning}|${s.apkDownloading}|${s.apkTitle}"
        }

        fun shouldEmitNotificationUpdate(
            nowMs: Long,
            lastPostMs: Long,
            fingerprint: String,
            lastFingerprint: String,
            progressPct: Int,
            forceUpdate: Boolean
        ): Boolean {
            if (forceUpdate) return true
            if (fingerprint != lastFingerprint) return true
            if (progressPct <= 0 || progressPct >= 100) return true
            return (nowMs - lastPostMs) >= NOTIF_THROTTLE_MS
        }

        fun buildNotificationSummary(
            s: WorkSnapshot,
            tr: (String) -> String = { it }
        ): NotificationSummary {
            val totalBg = s.runningBgCount + s.pausedBgCount

            if (s.queueRunning && totalBg > 0) {
                val baseTitle = tr("Фоновая обработка")
                val qName = s.queueTitle.take(28)
                val title = if (qName.isNotBlank()) "$baseTitle (${totalBg + 1}): $qName" else "$baseTitle (${totalBg + 1})"
                val content = s.queueStatus.ifBlank { "${s.primaryBgStage} • ${s.primaryBgDetail}" }
                return NotificationSummary(
                    title = title,
                    content = content,
                    progressPct = s.queueProgressPct.coerceIn(0, 100),
                    showProgress = true,
                    ongoing = true,
                    showPauseAction = s.runningBgCount > 0,
                    showCancelAction = true
                )
            }

            if (s.queueRunning) {
                val qLabel = tr("Обработка очереди")
                val title = if (s.queueTitle.isNotBlank()) "$qLabel: ${s.queueTitle.take(36)}" else qLabel
                val content = s.queueStatus.ifBlank { tr("Выполнение в фоновом режиме...") }
                return NotificationSummary(
                    title = title,
                    content = content,
                    progressPct = s.queueProgressPct.coerceIn(0, 100),
                    showProgress = true,
                    ongoing = true,
                    showCancelAction = true
                )
            }

            if (totalBg > 0) {
                val title = if (totalBg > 1) {
                    "${tr("Фоновые задачи")} ($totalBg): ${s.primaryBgTitle.take(30)}..."
                } else {
                    val pfx = if (s.runningBgCount == 0) "⏸ " else "⬇️ "
                    "$pfx${s.primaryBgTitle.take(40)}"
                }
                val content = "${s.primaryBgStage} • ${s.primaryBgDetail}"
                return NotificationSummary(
                    title = title,
                    content = content,
                    progressPct = s.primaryBgPct.coerceIn(0, 100),
                    showProgress = true,
                    ongoing = s.runningBgCount > 0,
                    showPauseAction = s.runningBgCount > 0,
                    showResumeAction = s.runningBgCount == 0 && s.pausedBgCount > 0,
                    showCancelAction = true
                )
            }

            if (s.apkDownloading) {
                val title = "${tr("Загрузка обновления")}: ${s.apkTitle.take(32)}"
                val content = "${tr("Скачивание APK в фоне")} (${s.apkPct.coerceIn(0, 100)}%)"
                return NotificationSummary(
                    title = title,
                    content = content,
                    progressPct = s.apkPct.coerceIn(0, 100),
                    showProgress = true,
                    ongoing = true
                )
            }

            val parts = mutableListOf<String>()
            if (s.dbiRunning) parts.add("DBI HTTP :8080")
            if (s.activeSeedingCount > 0) parts.add("${tr("Раздачи")}: ${s.activeSeedingCount}/${s.totalSeedingCount}")
            val content = if (parts.isNotEmpty()) parts.joinToString(" • ") else tr("Ожидание задач")
            return NotificationSummary(
                title = tr("Фоновые службы STORM SWITCH BOX"),
                content = content,
                progressPct = 0,
                showProgress = false,
                ongoing = true,
                showStopServersAction = true
            )
        }

        fun syncService(context: Context, forceUpdate: Boolean = false) {
            val appCtx = context.applicationContext
            val snapshot = captureWorkSnapshot()
            if (!hasActiveWork(snapshot)) {
                lastNotificationFingerprint = ""
                val svc = activeServiceRef
                if (svc != null) {
                    svc.stopServiceCleanly()
                } else {
                    try {
                        val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager
                        nm?.cancel(NOTIF_ID)
                    } catch (_: Throwable) {}
                }
                return
            }

            val runningSvc = activeServiceRef
            if (isServiceRunning && runningSvc != null) {
                runningSvc.refreshLocksAndNotification(snapshot, forceUpdate)
                return
            }

            val intent = Intent(appCtx, StormBackgroundService::class.java).apply {
                action = ACTION_SYNC_STATE
            }
            try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    appCtx.startForegroundService(intent)
                } else {
                    appCtx.startService(intent)
                }
            } catch (_: Throwable) {
                // Запасной вариант: если ОС запретила старт FGS в фоне, обновляем уведомление напрямую
                postNotificationDirectly(appCtx, snapshot)
            }
        }

        fun notifyTaskFinished(context: Context, title: String, detail: String, isError: Boolean = false) {
            if (isAppInForeground) return
            val appCtx = context.applicationContext
            try {
                ensureNotificationChannels(appCtx)
                val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
                val pi = buildMainActivityPendingIntent(appCtx, 200)
                val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    Notification.Builder(appCtx, NOTIF_DONE_CHANNEL_ID)
                } else {
                    @Suppress("DEPRECATION")
                    Notification.Builder(appCtx)
                }
                val iconRes = if (isError) android.R.drawable.stat_notify_error else R.mipmap.ic_launcher
                val notif = builder
                    .setSmallIcon(iconRes)
                    .setContentTitle(title.take(64))
                    .setContentText(detail.take(160))
                    .setStyle(Notification.BigTextStyle().bigText(detail))
                    .setContentIntent(pi)
                    .setAutoCancel(true)
                    .build()
                val notifId = NOTIF_DONE_ID + ((System.currentTimeMillis() % 1000L).toInt())
                nm.notify(notifId, notif)
            } catch (_: Throwable) {}
        }

        private fun ensureNotificationChannels(context: Context) {
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
            try {
                val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
                val bgChannel = NotificationChannel(
                    NOTIF_CHANNEL_ID,
                    StormLocalization.tr("Фоновые задачи STORM SWITCH BOX", currentLangCode),
                    NotificationManager.IMPORTANCE_LOW
                ).apply {
                    description = StormLocalization.tr("Фоновая загрузка и сборка мульти-контента", currentLangCode)
                    setShowBadge(false)
                }
                nm.createNotificationChannel(bgChannel)

                val doneChannel = NotificationChannel(
                    NOTIF_DONE_CHANNEL_ID,
                    StormLocalization.tr("Уведомления о завершении задач", currentLangCode),
                    NotificationManager.IMPORTANCE_DEFAULT
                ).apply {
                    description = StormLocalization.tr("Оповещения о завершении или ошибке фоновой обработки", currentLangCode)
                }
                nm.createNotificationChannel(doneChannel)
            } catch (_: Throwable) {}
        }

        private fun buildMainActivityPendingIntent(context: Context, reqCode: Int): PendingIntent {
            val intent = Intent(context, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            }
            val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
            } else {
                PendingIntent.FLAG_UPDATE_CURRENT
            }
            return PendingIntent.getActivity(context, reqCode, intent, flags)
        }

        private fun buildServiceActionPendingIntent(context: Context, action: String, reqCode: Int): PendingIntent {
            val intent = Intent(context, StormBackgroundService::class.java).apply {
                this.action = action
            }
            val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
            } else {
                PendingIntent.FLAG_UPDATE_CURRENT
            }
            return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                PendingIntent.getForegroundService(context, reqCode, intent, flags)
            } else {
                PendingIntent.getService(context, reqCode, intent, flags)
            }
        }

        @Suppress("DEPRECATION")
        private fun addCompatAction(
            builder: Notification.Builder,
            title: String,
            pi: PendingIntent
        ) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                builder.addAction(Notification.Action.Builder(null, title, pi).build())
            } else {
                builder.addAction(0, title, pi)
            }
        }

        private fun buildForegroundNotification(context: Context, snapshot: WorkSnapshot): Notification {
            val lang = currentLangCode
            val summary = buildNotificationSummary(snapshot) { s -> StormLocalization.tr(s, lang) }
            val contentPi = buildMainActivityPendingIntent(context, 100)

            val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                Notification.Builder(context, NOTIF_CHANNEL_ID)
            } else {
                @Suppress("DEPRECATION")
                Notification.Builder(context)
            }

            builder
                .setSmallIcon(R.mipmap.ic_launcher)
                .setContentTitle(summary.title)
                .setContentText(summary.content)
                .setContentIntent(contentPi)
                .setOngoing(summary.ongoing)
                .setOnlyAlertOnce(true)

            if (summary.showProgress) {
                builder.setProgress(100, summary.progressPct.coerceIn(0, 100), false)
            } else {
                builder.setProgress(0, 0, false)
            }

            if (summary.showPauseAction) {
                addCompatAction(
                    builder,
                    StormLocalization.tr("Пауза", lang),
                    buildServiceActionPendingIntent(context, ACTION_PAUSE_ALL, 101)
                )
            }
            if (summary.showResumeAction) {
                addCompatAction(
                    builder,
                    StormLocalization.tr("Продолжить", lang),
                    buildServiceActionPendingIntent(context, ACTION_RESUME_ALL, 102)
                )
            }
            if (summary.showCancelAction) {
                addCompatAction(
                    builder,
                    StormLocalization.tr("Отмена", lang),
                    buildServiceActionPendingIntent(context, ACTION_CANCEL_ALL, 103)
                )
            }
            if (summary.showStopServersAction) {
                addCompatAction(
                    builder,
                    StormLocalization.tr("Остановить службы", lang),
                    buildServiceActionPendingIntent(context, ACTION_STOP_SERVERS, 104)
                )
            }

            return builder.build()
        }

        private fun postNotificationDirectly(context: Context, snapshot: WorkSnapshot) {
            try {
                ensureNotificationChannels(context)
                val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
                nm.notify(NOTIF_ID, buildForegroundNotification(context, snapshot))
            } catch (_: Throwable) {}
        }

        private fun handlePauseAllAction(context: Context) {
            for (t in MainActivity.bgPipelineTasks) {
                if (t.state == MainActivity.BgTaskState.RUNNING) {
                    t.controller.pause()
                    t.state = MainActivity.BgTaskState.PAUSED
                    t.update(stage = "⏸ На паузе", detail = "Задача поставлена на паузу")
                }
            }
            MainActivity.persistBgTasksToDiskStatic(context)
            MainActivity.activeMainActivity?.refreshTaskManagerUI()
        }

        private fun handleResumeAllAction(context: Context) {
            for (t in MainActivity.bgPipelineTasks) {
                if (t.state == MainActivity.BgTaskState.PAUSED) {
                    if (t.isThreadAlive) {
                        t.controller.resume()
                        t.state = MainActivity.BgTaskState.RUNNING
                        t.update(detail = "Возобновление выполнения...")
                    } else {
                        MainActivity.activeMainActivity?.resumePausedTaskFromService(t)
                    }
                }
            }
            MainActivity.persistBgTasksToDiskStatic(context)
            MainActivity.activeMainActivity?.refreshTaskManagerUI()
        }

        private fun handleCancelAllAction(context: Context) {
            if (isQueueRunning) {
                cancelQueueRequested = true
                StormNczEngine.cancelRequested = true
                try { activeQueueThread?.interrupt() } catch (_: Throwable) {}
            }
            for (t in MainActivity.bgPipelineTasks) {
                if (t.state == MainActivity.BgTaskState.RUNNING || t.state == MainActivity.BgTaskState.PAUSED) {
                    t.controller.cancel()
                    t.state = MainActivity.BgTaskState.CANCELLED
                    t.update(stage = "⏹ Отменено", detail = "Задача отменена пользователем")
                }
            }
            MainActivity.persistBgTasksToDiskStatic(context)
            MainActivity.activeMainActivity?.refreshTaskManagerUI()
        }

        private fun handleStopServersAction(context: Context) {
            try { dbiServer?.stop() } catch (_: Throwable) {}
            dbiServer = null
            dbiServerRunning = false
            try {
                RuTrackerCloudEngine.pauseAllSeeding()
                RuTrackerCloudEngine.flushSeedingStateSync()
            } catch (_: Throwable) {}
            MainActivity.persistBgTasksToDiskStatic(context)
            MainActivity.activeMainActivity?.refreshTaskManagerUI()
        }
    }
}
