package com.storm.switchbox

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.ActivityManager
import android.app.AlertDialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.Rect
import android.net.ConnectivityManager
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.os.StatFs
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import android.provider.Settings
import android.util.Log
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.ViewTreeObserver
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.CheckBox
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.net.Inet4Address
import java.net.NetworkInterface
import java.util.Locale
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

class MainActivity : Activity() {

    companion object {
        private const val TAG = "MainActivity"
        private const val REQ_STORAGE = 1001
        private const val REQ_NOTIFY = 1002
        private const val REQ_PICK_FILES = 2001
        private const val REQ_PICK_FOLDER = 2002
        private const val REQ_UNKNOWN_SOURCES = 2003
        private const val COPY_HEADROOM_BYTES = 64L * 1024L * 1024L
        private const val IMPORTS_MAX_AGE_MS = 24L * 60L * 60L * 1000L
        private const val UI_PREFS_NAME = "storm_ui_prefs"
        private const val PREF_THEME_IS_LIGHT = "theme_is_light"
        private const val PREF_THEME_BG_HEX = "theme_bg_hex"
        private const val PREF_ALL_FILES_PROMPT_SHOWN = "all_files_prompt_shown"
        private const val PREF_WEBVIEW_OUTDATED_SHOWN = "webview_outdated_notice_shown"
        private const val DEFAULT_LIGHT_BG_HEX = "#F8FAFD"
        private const val DEFAULT_DARK_BG_HEX = "#0A091C"
        private val SECONDARY_SD_REGEX = Regex("^/storage/[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}(/.*)?$")
        private val CHROME_MAJOR_REGEX = Regex("Chrome/(\\d+)")
        private val SINGLE_PICK_MODES = setOf(
            "keys", "keys_switch2", "keys_s2_title", "keys_3ds",
            "icon", "rt_slot_icon", "audio", "rt_slot_audio", "torrent", "inspector", "control_in",
            "cat_cover_file", "cover_replace"
        )

        @JvmStatic
        fun extractArchiveNative(archivePath: String, destDir: String): String {
            return AndroidArchiveExtractor.extractToJson(archivePath, destDir)
        }
    }

    private external fun nativeRegisterExtractor()

    private lateinit var webView: WebView
    @Volatile private var serverPort: Int = 0
    @Volatile private var sessionToken: String = ""
    private var pendingPickMode: String = "convert"
    private var pendingFolderTarget: String = "output"
    private var pendingInstallApkPath: String? = null
    private val ioExecutor = Executors.newSingleThreadExecutor()
    private val backendStartInFlight = AtomicBoolean(false)
    @Volatile private var backendStarted: Boolean = false
    @Volatile private var waitingForLegacyStoragePerm: Boolean = false
    @Volatile private var currentDataDirPath: String = ""
    @Volatile private var webPageLoaded: Boolean = false
    @Volatile private var currentSystemBarsLight: Boolean = true
    @Volatile private var currentSystemBarsBgColor: Int = Color.parseColor(DEFAULT_LIGHT_BG_HEX)
    private var pendingIncomingIntent: Intent? = null
    private var lastImeInsetCss: String = ""
    private var lastCutoutTopCss: String = ""
    private var lastCutoutBottomCss: String = ""
    private var lastCutoutLeftCss: String = ""
    private var lastCutoutRightCss: String = ""
    private var legacyImeLayoutListener: ViewTreeObserver.OnGlobalLayoutListener? = null
    private var backInvokedCallback: Any? = null

    private val stormRoot: File
        get() = File(Environment.getExternalStorageDirectory(), "STORM SWITCH BOX")

    private fun uiPrefs() = getSharedPreferences(UI_PREFS_NAME, Context.MODE_PRIVATE)

    private fun dpToPx(dp: Float): Int {
        return TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, dp, resources.displayMetrics).toInt()
    }

    private fun formatFileSizeShort(bytes: Long): String {
        val safe = bytes.coerceAtLeast(0L)
        if (safe == 0L) return "0 KB"
        val kb = safe / 1024.0
        if (safe < 1024L * 1024L) {
            return if (kb < 10.0) {
                String.format(Locale.US, "%.1f KB", maxOf(0.1, kb))
            } else {
                String.format(Locale.US, "%.0f KB", minOf(999.0, kb))
            }
        }
        val mb = safe / (1024.0 * 1024.0)
        if (safe < 1024L * 1024L * 1024L) {
            return if (mb < 10.0) {
                String.format(Locale.US, "%.1f MB", mb)
            } else {
                String.format(Locale.US, "%.0f MB", mb)
            }
        }
        val gb = safe / (1024.0 * 1024.0 * 1024.0)
        return String.format(Locale.US, "%.2f GB", gb)
    }

    private fun hasLegacyStoragePermissions(): Boolean {
        if (Build.VERSION.SDK_INT !in Build.VERSION_CODES.M..Build.VERSION_CODES.Q) return true
        return checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED &&
            checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
    }

    private fun hasAllFilesAccess(): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            Environment.isExternalStorageManager()
        } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            hasLegacyStoragePermissions()
        } else {
            // API 21-22 grants WRITE_EXTERNAL_STORAGE at install time
            true
        }
    }

    private fun isLowRamOrLegacyDevice(): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return true
        if (Build.SUPPORTED_64_BIT_ABIS.isEmpty()) return true
        val am = getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager ?: return false
        return am.isLowRamDevice || am.memoryClass <= 128
    }

    private fun isSecondarySdPath(file: File): Boolean {
        val abs = file.absolutePath
        if (SECONDARY_SD_REGEX.matches(abs)) return true
        val primaryAbs = Environment.getExternalStorageDirectory().absolutePath
        return abs.startsWith("/storage/") &&
            !abs.startsWith("/storage/emulated") &&
            !abs.startsWith("/storage/self") &&
            abs != primaryAbs &&
            !abs.startsWith("$primaryAbs/")
    }

    private fun isDirWritable(dir: File): Boolean {
        return runCatching {
            if (!dir.exists() && !dir.mkdirs()) return@runCatching false
            val probe = File(dir, ".storm_probe_${System.nanoTime()}")
            probe.writeText("ok", Charsets.UTF_8)
            probe.delete()
            true
        }.getOrDefault(false)
    }

    private fun activeDataDir(): File {
        if (hasAllFilesAccess()) {
            val ext = stormRoot
            if (isDirWritable(ext)) return ext
        }
        return File(filesDir, "storm_switch_box").apply { mkdirs() }
    }

    private fun copyDirMissing(src: File, dst: File) {
        if (!src.isDirectory) return
        dst.mkdirs()
        src.listFiles()?.forEach { entry ->
            val target = File(dst, entry.name)
            if (entry.isDirectory) {
                copyDirMissing(entry, target)
            } else if (entry.isFile && !target.exists()) {
                runCatching { entry.copyTo(target, overwrite = false) }
            }
        }
    }

    private fun migrateMissingDataDir(srcDir: File, dstDir: File) {
        if (!srcDir.isDirectory || srcDir.absolutePath == dstDir.absolutePath) return
        dstDir.mkdirs()
        val filesToMigrate = listOf(
            "ssb_native.settings.json",
            "ssb_native.settings.json.good.bak",
            "history.json",
            "persisted_tasks.json",
            "rutracker_seeding_state.json",
        )
        for (name in filesToMigrate) {
            val src = File(srcDir, name)
            val dst = File(dstDir, name)
            if (src.isFile && !dst.exists()) {
                runCatching { src.copyTo(dst, overwrite = false) }
            }
        }
        for (sub in listOf("icons", "covers", "keys")) {
            copyDirMissing(File(srcDir, sub), File(dstDir, sub))
        }
    }

    private fun syncActiveDataDirIfChanged() {
        val prevPath = currentDataDirPath
        if (prevPath.isEmpty()) return
        val latest = activeDataDir()
        if (latest.absolutePath == prevPath) return
        val prevDir = File(prevPath)
        currentDataDirPath = latest.absolutePath
        ioExecutor.execute {
            runCatching {
                migrateMissingDataDir(prevDir, latest)
                extractForwarderAssets(latest)
                AndroidTorrentEngine.updateDataDir(latest)
                RustCore.updateDataDir(latest.absolutePath)
            }
        }
    }

    private fun collectReferencedImportPaths(dataDir: File): Set<String> {
        val refs = HashSet<String>()
        val tasksFile = File(dataDir, "persisted_tasks.json")
        if (!tasksFile.isFile) return refs
        runCatching {
            val raw = tasksFile.readText(Charsets.UTF_8)
            val importsDir = File(dataDir, "imports")
            val importsPath = importsDir.absolutePath
            if (!raw.contains(importsPath) && !raw.contains("/imports/")) return@runCatching
            val arr = JSONArray(raw.trimStart('\uFEFF').trim())
            for (i in 0 until arr.length()) {
                val obj = arr.optJSONObject(i) ?: continue
                for (key in listOf("inputPath", "input_path", "path", "sourcePath", "source_path")) {
                    val v = obj.optString(key, "")
                    if (v.isNotBlank()) {
                        refs.add(v)
                        runCatching { refs.add(File(v).canonicalPath) }
                    }
                }
            }
        }
        return refs
    }

    private fun cleanupStaleImports(dataDir: File, maxAgeMs: Long = IMPORTS_MAX_AGE_MS): Int {
        val importsDir = File(dataDir, "imports")
        if (!importsDir.isDirectory) return 0
        val cutoff = System.currentTimeMillis() - maxAgeMs
        val referenced = collectReferencedImportPaths(dataDir)
        var removed = 0

        fun sweep(dir: File) {
            dir.listFiles()?.forEach { entry ->
                if (entry.isDirectory) {
                    sweep(entry)
                    val remaining = entry.listFiles()
                    if (remaining != null && remaining.isEmpty() && entry.lastModified() < cutoff) {
                        runCatching { entry.delete() }
                    }
                } else if (entry.isFile) {
                    if (entry.lastModified() >= cutoff) return@forEach
                    val abs = entry.absolutePath
                    val canon = runCatching { entry.canonicalPath }.getOrDefault(abs)
                    if (referenced.contains(abs) || referenced.contains(canon)) return@forEach
                    if (runCatching { entry.delete() }.getOrDefault(false)) {
                        removed++
                    }
                }
            }
        }

        sweep(importsDir)
        if (removed > 0) {
            Log.i(TAG, "Purged $removed stale files from ${importsDir.absolutePath}")
        }
        return removed
    }

    private fun ensureBackgroundServiceRunning() {
        StormBackgroundService.startIfNeeded(applicationContext)
    }

    private fun detectOsLanguage(): String = StormAndroidL10n.detectOsLang()

    private fun extractForwarderAssets(dataDir: File) {
        val dstDir = File(dataDir, "tools/forwarder")
        dstDir.mkdirs()
        for (name in listOf("main", "main.npdm")) {
            val outFile = File(dstDir, name)
            if (!outFile.exists() || outFile.length() == 0L) {
                runCatching {
                    assets.open("forwarder/$name").use { input ->
                        FileOutputStream(outFile).use { output -> input.copyTo(output) }
                    }
                }
            }
        }
    }

    private fun parseBgColorSafe(bgHex: String?, isLight: Boolean): Int {
        val fallback = if (isLight) DEFAULT_LIGHT_BG_HEX else DEFAULT_DARK_BG_HEX
        val candidate = bgHex?.trim().orEmpty()
        if (candidate.isNotEmpty()) {
            runCatching { return Color.parseColor(candidate) }
        }
        return Color.parseColor(fallback)
    }

    private fun applySystemBarsTheme(isLight: Boolean, bgHex: String?, persist: Boolean) {
        val color = parseBgColorSafe(bgHex, isLight)
        currentSystemBarsLight = isLight
        currentSystemBarsBgColor = color
        if (persist) {
            val normalizedHex = String.format(Locale.US, "#%06X", 0xFFFFFF and color)
            uiPrefs().edit()
                .putBoolean(PREF_THEME_IS_LIGHT, isLight)
                .putString(PREF_THEME_BG_HEX, normalizedHex)
                .apply()
        }
        if (::webView.isInitialized) {
            webView.setBackgroundColor(color)
        }
        window.decorView.setBackgroundColor(color)
        @Suppress("DEPRECATION")
        run {
            window.statusBarColor = color
            window.navigationBarColor = color
        }
        runCatching {
            val controller = WindowInsetsControllerCompat(window, window.decorView)
            controller.isAppearanceLightStatusBars = isLight
            controller.isAppearanceLightNavigationBars = isLight
        }
        if (Build.VERSION.SDK_INT in Build.VERSION_CODES.M..Build.VERSION_CODES.Q) {
            @Suppress("DEPRECATION")
            var vis = window.decorView.systemUiVisibility
            @Suppress("DEPRECATION")
            vis = if (isLight) {
                vis or View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
            } else {
                vis and View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR.inv()
            }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                @Suppress("DEPRECATION")
                vis = if (isLight) {
                    vis or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
                } else {
                    vis and View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR.inv()
                }
            }
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = vis
        }
    }

    private fun detectWebViewChromiumMajor(ws: WebSettings): Int {
        var pkgMajor = 0
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val pkg = runCatching { WebView.getCurrentWebViewPackage() }.getOrNull()
            val ver = pkg?.versionName.orEmpty()
            pkgMajor = ver.substringBefore('.').toIntOrNull() ?: 0
        } else {
            val candidates = listOf(
                "com.google.android.webview",
                "com.android.webview",
                "com.android.chrome"
            )
            for (pkgName in candidates) {
                val ver = runCatching {
                    @Suppress("DEPRECATION")
                    packageManager.getPackageInfo(pkgName, 0).versionName
                }.getOrNull().orEmpty()
                val m = ver.substringBefore('.').toIntOrNull() ?: 0
                if (m > 0) {
                    pkgMajor = m
                    break
                }
            }
        }
        val ua = runCatching { ws.userAgentString }.getOrNull().orEmpty()
        val uaMajor = CHROME_MAJOR_REGEX.find(ua)?.groupValues?.getOrNull(1)?.toIntOrNull() ?: 0
        return when {
            uaMajor > 0 -> uaMajor
            else -> pkgMajor
        }
    }

    private fun checkLegacyWebViewNotice(ws: WebSettings) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) return
        val major = detectWebViewChromiumMajor(ws)
        if (major in 1..59) {
            Log.w(TAG, "Outdated WebView Chromium major version $major on API ${Build.VERSION.SDK_INT}")
            val prefs = uiPrefs()
            if (prefs.getBoolean(PREF_WEBVIEW_OUTDATED_SHOWN, false)) return
            prefs.edit().putBoolean(PREF_WEBVIEW_OUTDATED_SHOWN, true).apply()
            val lang = detectOsLanguage()
            window.decorView.post {
                if (isFinishing || isDestroyed) return@post
                AlertDialog.Builder(this)
                    .setTitle(StormAndroidL10n.webviewOutdatedTitle(lang))
                    .setMessage(StormAndroidL10n.webviewOutdatedMessage(lang, major))
                    .setPositiveButton(StormAndroidL10n.openInBrowser(lang)) { _, _ ->
                        openHttpsExternalUrl("https://play.google.com/store/apps/details?id=com.google.android.webview")
                    }
                    .setNegativeButton(StormAndroidL10n.close(lang), null)
                    .show()
            }
        }
    }

    private fun buildAppStartUrl(port: Int, token: String): String {
        val lowRamQuery = if (isLowRamOrLegacyDevice()) "&lowRam=1" else ""
        return "http://127.0.0.1:$port/?token=$token$lowRamQuery"
    }

    private fun showStartupErrorUi(detail: String) {
        val lang = detectOsLanguage()
        val bgHex = String.format(Locale.US, "#%06X", 0xFFFFFF and currentSystemBarsBgColor)
        val fgHex = if (currentSystemBarsLight) "#000000" else "#FFFFFF"
        val mutedHex = if (currentSystemBarsLight) "#334155" else "#CBD5E1"
        val escapedTitle = escapeHtml(StormAndroidL10n.startupErrorTitle(lang))
        val escapedMsg = escapeHtml(StormAndroidL10n.startupErrorMessage(lang))
        val escapedDetail = escapeHtml(detail)
        val escapedRetry = escapeHtml(StormAndroidL10n.retry(lang))
        val html = """
            <!doctype html>
            <html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
            <style>
              body{margin:0;padding:24px;min-height:100vh;box-sizing:border-box;display:flex;align-items:center;justify-content:center;background:$bgHex;color:$fgHex;font-family:sans-serif;}
              .box{max-width:460px;width:100%;border:1px solid rgba(128,128,128,.35);border-radius:8px;padding:20px;}
              h1{font-size:18px;margin:0 0 10px 0;}
              p{font-size:14px;line-height:1.45;margin:0 0 12px 0;color:$mutedHex;}
              pre{font-size:12px;white-space:pre-wrap;word-break:break-word;background:rgba(128,128,128,.12);padding:10px;border-radius:6px;margin:0 0 16px 0;}
              button{background:#0284C7;color:#FFFFFF;border:0;border-radius:6px;padding:10px 18px;font-size:14px;font-weight:700;}
            </style></head>
            <body><div class="box">
              <h1>$escapedTitle</h1>
              <p>$escapedMsg</p>
              <pre>$escapedDetail</pre>
              <button onclick="if(window.StormAndroid)window.StormAndroid.retryStartup();">$escapedRetry</button>
            </div></body></html>
        """.trimIndent()
        runOnUiThread {
            if (isFinishing || isDestroyed) return@runOnUiThread
            if (::webView.isInitialized) {
                webView.loadDataWithBaseURL("about:blank", html, "text/html", "utf-8", null)
            }
            AlertDialog.Builder(this)
                .setTitle(StormAndroidL10n.startupErrorTitle(lang))
                .setMessage("${StormAndroidL10n.startupErrorMessage(lang)}\n\n$detail")
                .setPositiveButton(StormAndroidL10n.retry(lang)) { _, _ ->
                    startBackendAsync()
                }
                .setNegativeButton(StormAndroidL10n.close(lang), null)
                .show()
        }
    }

    private fun escapeHtml(raw: String): String {
        return raw.replace("&", "&amp;")
            .replace("<", "&lt;")
            .replace(">", "&gt;")
            .replace("\"", "&quot;")
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun createAndAttachWebView(): WebView {
        if (::webView.isInitialized) {
            runCatching {
                webView.stopLoading()
                webView.removeJavascriptInterface("StormAndroid")
                (webView.parent as? ViewGroup)?.removeView(webView)
                webView.removeAllViews()
                webView.destroy()
            }
        }
        webPageLoaded = false
        val wv = WebView(this)
        wv.setBackgroundColor(currentSystemBarsBgColor)
        val ws = wv.settings
        ws.javaScriptEnabled = true
        ws.domStorageEnabled = true
        ws.databaseEnabled = true
        ws.allowFileAccess = false
        ws.allowContentAccess = false
        ws.mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        ws.useWideViewPort = true
        ws.loadWithOverviewMode = false
        ws.setSupportZoom(false)
        ws.builtInZoomControls = false
        // Do NOT force ws.textZoom = 100 so Android OS accessibility font scaling is respected (P1-018)

        CookieManager.getInstance().setAcceptCookie(true)
        wv.webChromeClient = WebChromeClient()
        wv.webViewClient = object : WebViewClient() {
            private fun isAllowedOrigin(u: String): Boolean {
                val port = serverPort
                if (u == "about:blank") return true
                return port > 0 && u.startsWith("http://127.0.0.1:$port/")
            }
            override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
                val u = request?.url?.toString() ?: return false
                if (isAllowedOrigin(u)) return false
                if (u.startsWith("https://")) {
                    runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u))) }
                }
                return true
            }
            @Suppress("DEPRECATION")
            override fun shouldOverrideUrlLoading(view: WebView?, url: String?): Boolean {
                val u = url ?: return false
                if (isAllowedOrigin(u)) return false
                if (u.startsWith("https://")) {
                    runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u))) }
                }
                return true
            }
            override fun onPageFinished(view: WebView?, url: String?) {
                super.onPageFinished(view, url)
                if (url.isNullOrBlank() || url == "about:blank") return
                webPageLoaded = true
                if (isLowRamOrLegacyDevice()) {
                    view?.evaluateJavascript(
                        "(function(){if(document.body)document.body.classList.add('low-ram');})();",
                        null
                    )
                }
                injectViewportInsetsJs(force = true)
                pendingIncomingIntent?.let { inc ->
                    pendingIncomingIntent = null
                    handleIncomingIntent(inc)
                }
            }
            override fun onRenderProcessGone(view: WebView?, detail: RenderProcessGoneDetail?): Boolean {
                val crashed = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    detail?.didCrash() == true
                } else {
                    true
                }
                Log.e(TAG, "WebView render process gone (didCrash=$crashed); recreating WebView")
                runOnUiThread {
                    if (isFinishing || isDestroyed) return@runOnUiThread
                    Toast.makeText(
                        this@MainActivity,
                        StormAndroidL10n.webviewReloading(detectOsLanguage()),
                        Toast.LENGTH_SHORT
                    ).show()
                    val fresh = createAndAttachWebView()
                    applyImmersiveFullscreen()
                    if (serverPort > 0 && sessionToken.isNotEmpty()) {
                        fresh.loadUrl(buildAppStartUrl(serverPort, sessionToken))
                    } else {
                        startBackendAsync()
                    }
                }
                return true
            }
        }
        wv.addJavascriptInterface(AndroidBridge(), "StormAndroid")
        webView = wv
        setupInsetsListener()
        setContentView(webView)
        return wv
    }

    private fun startBackendAsync() {
        if (!backendStartInFlight.compareAndSet(false, true)) return
        ioExecutor.execute {
            try {
                RustCore.setSecretsDir(AndroidSecretStore.getSecretsDir())
                RustCore.setLowRamMode(isLowRamOrLegacyDevice())
                val dataDir = activeDataDir()
                if (hasAllFilesAccess()) {
                    migrateMissingDataDir(File(filesDir, "storm_switch_box"), dataDir)
                }
                currentDataDirPath = dataDir.absolutePath
                extractForwarderAssets(dataDir)
                cleanupStaleImports(dataDir)
                val endpoint = RustCore.startServer(dataDir.absolutePath, detectOsLanguage())
                nativeRegisterExtractor()
                val parts = endpoint.split(":", limit = 2)
                val port = parts.getOrNull(0)?.toIntOrNull() ?: 0
                val token = parts.getOrNull(1) ?: ""
                if (port <= 0 || token.isBlank()) {
                    throw IllegalStateException("RustCore.startServer returned invalid endpoint: '$endpoint'")
                }
                serverPort = port
                sessionToken = token
                backendStarted = true

                // Resume persisted BitTorrent seeding automatically on app launch without blocking UI thread
                runCatching {
                    val seedFile = File(dataDir, "rutracker_seeding_state.json")
                    val hasSeedState = seedFile.isFile && seedFile.length() > 4L
                    val autoSeed = runCatching {
                        val sf = File(dataDir, "ssb_native.settings.json")
                        val legacySf = File(dataDir, "settings.json")
                        val targetSf = if (sf.isFile) sf else legacySf
                        if (targetSf.isFile) JSONObject(targetSf.readText(Charsets.UTF_8)).optBoolean("RuTrackerAutoSeed", false)
                        else false
                    }.getOrDefault(false)
                    if (hasSeedState || autoSeed) {
                        AndroidTorrentEngine.ensureStarted(dataDir)
                    }
                }

                runOnUiThread {
                    if (!isFinishing && !isDestroyed && ::webView.isInitialized) {
                        webView.loadUrl(buildAppStartUrl(port, token))
                    }
                }
            } catch (err: Throwable) {
                Log.e(TAG, "Background startup failed", err)
                showStartupErrorUi(err.message ?: err.javaClass.simpleName)
            } finally {
                backendStartInFlight.set(false)
            }
        }
    }

    private fun showAllFilesRationaleDialog(forceShow: Boolean) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R || hasAllFilesAccess()) return
        val prefs = uiPrefs()
        if (!forceShow && prefs.getBoolean(PREF_ALL_FILES_PROMPT_SHOWN, false)) return
        prefs.edit().putBoolean(PREF_ALL_FILES_PROMPT_SHOWN, true).apply()
        val lang = detectOsLanguage()
        runOnUiThread {
            if (isFinishing || isDestroyed) return@runOnUiThread
            AlertDialog.Builder(this)
                .setTitle(StormAndroidL10n.storagePermTitle(lang))
                .setMessage(StormAndroidL10n.storagePermMessage(lang))
                .setPositiveButton(StormAndroidL10n.openSettings(lang)) { _, _ ->
                    val launched = runCatching {
                        startActivity(
                            Intent(
                                Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,
                                Uri.parse("package:$packageName")
                            )
                        )
                    }.isSuccess
                    if (!launched) {
                        runCatching {
                            startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION))
                        }
                    }
                }
                .setNegativeButton(StormAndroidL10n.cancel(lang), null)
                .show()
        }
    }

    private fun registerPredictiveBack() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val cb = OnBackInvokedCallback {
                handleBackNavigation()
            }
            backInvokedCallback = cb
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                cb
            )
        }
    }

    private fun handleBackNavigation() {
        if (::webView.isInitialized && webPageLoaded) {
            webView.evaluateJavascript("window.__stormOnBack ? window.__stormOnBack() : 'root'") { res ->
                if (res == null || res.contains("root")) {
                    moveTaskToBack(true)
                }
            }
        } else {
            moveTaskToBack(true)
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // Restore saved theme color (defaulting to STORM MIDNIGHT #0A091C per DEF-038) before first frame
        val prefs = uiPrefs()
        val savedLight = prefs.getBoolean(PREF_THEME_IS_LIGHT, false)
        val savedBgHex = prefs.getString(
            PREF_THEME_BG_HEX,
            if (savedLight) DEFAULT_LIGHT_BG_HEX else DEFAULT_DARK_BG_HEX
        )
        applySystemBarsTheme(savedLight, savedBgHex, persist = false)

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), REQ_NOTIFY)
        } else if (Build.VERSION.SDK_INT in Build.VERSION_CODES.M..Build.VERSION_CODES.Q) {
            val missing = mutableListOf<String>()
            if (checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) != PackageManager.PERMISSION_GRANTED) {
                missing.add(Manifest.permission.READ_EXTERNAL_STORAGE)
            }
            if (checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) != PackageManager.PERMISSION_GRANTED) {
                missing.add(Manifest.permission.WRITE_EXTERNAL_STORAGE)
            }
            if (missing.isNotEmpty()) {
                // On API 23-25 defer initial external storage scan/bootstrap until permission result returns (P1-008)
                if (Build.VERSION.SDK_INT <= Build.VERSION_CODES.N_MR1) {
                    waitingForLegacyStoragePerm = true
                }
                requestPermissions(missing.toTypedArray(), REQ_STORAGE)
            }
        }

        AndroidSecretStore.init(applicationContext)
        AndroidTorrentEngine.setOnActiveWorkListener { ensureBackgroundServiceRunning() }
        if (extractIntentUris(intent).isNotEmpty()) {
            pendingIncomingIntent = intent
        }

        val wv = createAndAttachWebView()
        checkLegacyWebViewNotice(wv.settings)
        registerPredictiveBack()
        applyImmersiveFullscreen()
        window.decorView.post { if (!isFinishing && !isDestroyed) applyImmersiveFullscreen() }

        if (!waitingForLegacyStoragePerm) {
            startBackendAsync()
        }

        // Show localized rationale once on Android 11+ instead of hijacking every cold launch (P0-014)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R && !hasAllFilesAccess()) {
            window.decorView.post {
                if (!isFinishing && !isDestroyed) {
                    showAllFilesRationaleDialog(forceShow = false)
                }
            }
        }
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == REQ_STORAGE) {
            val wasWaiting = waitingForLegacyStoragePerm
            waitingForLegacyStoragePerm = false
            if (wasWaiting && !backendStarted) {
                startBackendAsync()
            } else {
                syncActiveDataDirIfChanged()
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        if (extractIntentUris(intent).isEmpty()) return
        if (serverPort > 0 && webPageLoaded) {
            handleIncomingIntent(intent)
        } else {
            pendingIncomingIntent = intent
        }
    }

    private fun extractIntentUris(incoming: Intent?): List<Uri> {
        if (incoming == null) return emptyList()
        val action = incoming.action ?: return emptyList()
        if (action != Intent.ACTION_VIEW && action != Intent.ACTION_SEND && action != Intent.ACTION_SEND_MULTIPLE) {
            return emptyList()
        }
        val uris = linkedSetOf<Uri>()
        incoming.data?.let { uris.add(it) }
        incoming.clipData?.let { clip ->
            for (i in 0 until clip.itemCount) {
                clip.getItemAt(i).uri?.let { uris.add(it) }
            }
        }
        if (action == Intent.ACTION_SEND) {
            @Suppress("DEPRECATION")
            val single = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                incoming.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            } else {
                incoming.getParcelableExtra(Intent.EXTRA_STREAM) as? Uri
            }
            single?.let { uris.add(it) }
        } else if (action == Intent.ACTION_SEND_MULTIPLE) {
            @Suppress("DEPRECATION")
            val multi = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                incoming.getParcelableArrayListExtra(Intent.EXTRA_STREAM, Uri::class.java)
            } else {
                incoming.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM)
            }
            multi?.forEach { uris.add(it) }
        }
        return uris.toList()
    }

    private fun handleIncomingIntent(incoming: Intent?) {
        val uris = extractIntentUris(incoming)
        if (uris.isEmpty()) return
        Toast.makeText(this, StormAndroidL10n.importing(), Toast.LENGTH_SHORT).show()
        ioExecutor.execute {
            val out = JSONArray()
            for (u in uris) {
                val direct = resolveDocumentUriToFile(u)
                val resolvedPath = direct?.absolutePath ?: copyUriToCache(u)
                if (!resolvedPath.isNullOrBlank()) out.put(resolvedPath)
            }
            if (out.length() > 0) {
                runOnUiThread {
                    if (!isFinishing && !isDestroyed) {
                        RustCore.onFilesPicked(out.toString(), "convert")
                    }
                }
            }
        }
    }

    private fun launchFilePicker(allowMultiple: Boolean) {
        val mime = when (pendingPickMode) {
            "icon", "rt_slot_icon", "cover_replace", "cat_cover_file" -> "image/*"
            "audio", "rt_slot_audio" -> "audio/*"
            else -> "*/*"
        }
        val openDoc = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = mime
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, allowMultiple)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        try {
            startActivityForResult(openDoc, REQ_PICK_FILES)
            return
        } catch (e: Throwable) {
            android.util.Log.d("MainActivity", "SAF OPEN_DOCUMENT fallback: ${e.message}")
        }
        val getContent = Intent(Intent.ACTION_GET_CONTENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = mime
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, allowMultiple)
        }
        try {
            startActivityForResult(Intent.createChooser(getContent, StormAndroidL10n.pickFiles()), REQ_PICK_FILES)
            return
        } catch (e: Throwable) {
            android.util.Log.d("MainActivity", "SAF GET_CONTENT fallback: ${e.message}")
        }
        Toast.makeText(this, StormAndroidL10n.noSafFallback(), Toast.LENGTH_LONG).show()
        showBuiltinFileBrowser(allowMultiple)
    }

    private fun launchFolderPicker() {
        val treeIntent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(
                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                    Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
                    Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION
            )
        }
        try {
            startActivityForResult(treeIntent, REQ_PICK_FOLDER)
            return
        } catch (e: Throwable) {
            android.util.Log.d("MainActivity", "SAF OPEN_DOCUMENT_TREE fallback: ${e.message}")
        }
        Toast.makeText(this, StormAndroidL10n.noSafFallback(), Toast.LENGTH_LONG).show()
        showBuiltinFolderBrowser()
    }

    private fun availableStorageRoots(): List<File> {
        val roots = mutableListOf<File>()
        val primary = Environment.getExternalStorageDirectory()
        if (primary.exists() && primary.canRead()) roots.add(primary)
        val storageDir = File("/storage")
        storageDir.listFiles()?.forEach { f ->
            if (f.isDirectory && f.canRead() &&
                f.name != "emulated" && f.name != "self" &&
                f.absolutePath != primary.absolutePath
            ) {
                roots.add(f)
            }
        }
        if (roots.isEmpty()) roots.add(activeDataDir())
        return roots
    }

    private fun showBuiltinFileBrowser(allowMultiple: Boolean) {
        val lang = detectOsLanguage()
        val roots = availableStorageRoots()
        var currentDir = roots.first()
        val selected = linkedSetOf<String>()

        val padH = dpToPx(16f)
        val padTop = dpToPx(12f)
        val padBot = dpToPx(6f)
        val listHeight = minOf(dpToPx(420f), (resources.displayMetrics.heightPixels * 0.72f).toInt())

        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(padH, padTop, padH, padBot)
        }
        val pathText = TextView(this).apply {
            textSize = 12f
            setPadding(0, 0, 0, dpToPx(8f))
        }
        val rootsRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.START
        }
        val listWrap = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val scroll = ScrollView(this).apply { addView(listWrap) }

        container.addView(rootsRow)
        container.addView(pathText)
        container.addView(scroll, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, listHeight))

        lateinit var dialog: AlertDialog

        fun render() {
            pathText.text = currentDir.absolutePath
            listWrap.removeAllViews()
            currentDir.parentFile?.takeIf { it.canRead() }?.let { parent ->
                val upBtn = Button(this).apply {
                    text = ".. (${parent.name.ifBlank { "/" }})"
                    isAllCaps = false
                    gravity = Gravity.START or Gravity.CENTER_VERTICAL
                    setOnClickListener { currentDir = parent; render() }
                }
                listWrap.addView(upBtn)
            }
            val children = currentDir.listFiles()
                ?.sortedWith(compareBy({ !it.isDirectory }, { it.name.lowercase() }))
                ?: emptyList()
            if (children.isEmpty()) {
                listWrap.addView(TextView(this).apply {
                    text = StormAndroidL10n.emptyDir(lang)
                    setPadding(dpToPx(6f), dpToPx(16f), dpToPx(6f), dpToPx(16f))
                })
                return
            }
            for (f in children) {
                if (f.isDirectory) {
                    val dirBtn = Button(this).apply {
                        text = "[DIR] ${f.name}"
                        isAllCaps = false
                        gravity = Gravity.START or Gravity.CENTER_VERTICAL
                        setOnClickListener { currentDir = f; render() }
                    }
                    listWrap.addView(dirBtn)
                } else {
                    val cb = CheckBox(this).apply {
                        text = "${f.name} (${formatFileSizeShort(f.length())})"
                        isChecked = selected.contains(f.absolutePath)
                        setOnCheckedChangeListener { _, checked ->
                            if (checked) {
                                if (!allowMultiple) selected.clear()
                                selected.add(f.absolutePath)
                                if (!allowMultiple) {
                                    val arr = JSONArray().apply { put(f.absolutePath) }
                                    RustCore.onFilesPicked(arr.toString(), pendingPickMode)
                                    dialog.dismiss()
                                }
                            } else {
                                selected.remove(f.absolutePath)
                            }
                        }
                    }
                    listWrap.addView(cb)
                }
            }
        }

        roots.forEachIndexed { idx, r ->
            rootsRow.addView(Button(this).apply {
                text = if (idx == 0) StormAndroidL10n.storage(lang) else r.name
                isAllCaps = false
                setOnClickListener { currentDir = r; render() }
            })
        }

        val builder = AlertDialog.Builder(this)
            .setTitle(StormAndroidL10n.pickFiles(lang))
            .setView(container)
            .setNegativeButton(StormAndroidL10n.cancel(lang), null)
        if (allowMultiple) {
            builder.setPositiveButton(StormAndroidL10n.confirm(lang)) { _, _ ->
                if (selected.isNotEmpty()) {
                    val arr = JSONArray()
                    selected.forEach { arr.put(it) }
                    RustCore.onFilesPicked(arr.toString(), pendingPickMode)
                }
            }
        }
        dialog = builder.create()
        render()
        dialog.show()
    }

    private fun showBuiltinFolderBrowser() {
        val lang = detectOsLanguage()
        val roots = availableStorageRoots()
        var currentDir = roots.first()

        val padH = dpToPx(16f)
        val padTop = dpToPx(12f)
        val padBot = dpToPx(6f)
        val listHeight = minOf(dpToPx(420f), (resources.displayMetrics.heightPixels * 0.72f).toInt())

        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(padH, padTop, padH, padBot)
        }
        val pathText = TextView(this).apply {
            textSize = 12f
            setPadding(0, 0, 0, dpToPx(8f))
        }
        val rootsRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val listView = ListView(this)
        container.addView(rootsRow)
        container.addView(pathText)
        container.addView(listView, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, listHeight))

        var entries: List<Pair<String, File>> = emptyList()
        fun render() {
            pathText.text = currentDir.absolutePath
            val items = mutableListOf<Pair<String, File>>()
            currentDir.parentFile?.takeIf { it.canRead() }?.let { items.add(".." to it) }
            currentDir.listFiles()
                ?.filter { it.isDirectory }
                ?.sortedBy { it.name.lowercase() }
                ?.forEach { items.add("[DIR] ${it.name}" to it) }
            entries = items
            listView.adapter = ArrayAdapter(this, android.R.layout.simple_list_item_1, items.map { it.first })
        }

        listView.setOnItemClickListener { _, _, pos, _ ->
            entries.getOrNull(pos)?.second?.let { next ->
                currentDir = next
                render()
            }
        }
        roots.forEachIndexed { idx, r ->
            rootsRow.addView(Button(this).apply {
                text = if (idx == 0) StormAndroidL10n.storage(lang) else r.name
                isAllCaps = false
                setOnClickListener { currentDir = r; render() }
            })
        }

        AlertDialog.Builder(this)
            .setTitle(StormAndroidL10n.pickFolder(lang))
            .setView(container)
            .setPositiveButton(StormAndroidL10n.selectHere(lang)) { _, _ ->
                if (Build.VERSION.SDK_INT <= Build.VERSION_CODES.Q && isSecondarySdPath(currentDir)) {
                    Toast.makeText(this, StormAndroidL10n.secondarySdReadOnly(lang), Toast.LENGTH_LONG).show()
                }
                RustCore.onFolderPicked(currentDir.absolutePath, pendingFolderTarget)
            }
            .setNegativeButton(StormAndroidL10n.cancel(lang), null)
            .show()
        render()
    }

    private fun openHttpsExternalUrl(url: String): Boolean {
        val trimmed = url.trim()
        val parsed = runCatching { Uri.parse(trimmed) }.getOrNull() ?: return false
        if (!parsed.scheme.equals("https", ignoreCase = true) || parsed.host.isNullOrBlank()) {
            Log.w(TAG, "Blocked non-HTTPS external browser request: $trimmed")
            return false
        }
        return runCatching {
            val intent = Intent(Intent.ACTION_VIEW, parsed).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            startActivity(intent)
            true
        }.getOrDefault(false)
    }

    private fun resolveLocalIpv4(): String {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            runCatching {
                val cm = getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager
                val active = cm?.activeNetwork
                val props = if (active != null) cm.getLinkProperties(active) else null
                var fallbackAddr: String? = null
                props?.linkAddresses?.forEach { la ->
                    val addr = la.address
                    if (addr is Inet4Address && !addr.isLoopbackAddress) {
                        val host = addr.hostAddress.orEmpty()
                        if (addr.isSiteLocalAddress) return host
                        if (fallbackAddr == null && host.isNotBlank()) fallbackAddr = host
                    }
                }
                if (!fallbackAddr.isNullOrBlank()) return fallbackAddr!!
            }
        }
        runCatching {
            val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager
            @Suppress("DEPRECATION")
            val ipInt = wm?.connectionInfo?.ipAddress ?: 0
            if (ipInt != 0) {
                return String.format(
                    Locale.US,
                    "%d.%d.%d.%d",
                    ipInt and 0xff,
                    (ipInt shr 8) and 0xff,
                    (ipInt shr 16) and 0xff,
                    (ipInt shr 24) and 0xff
                )
            }
        }
        runCatching {
            val ifaces = NetworkInterface.getNetworkInterfaces()
            while (ifaces != null && ifaces.hasMoreElements()) {
                val iface = ifaces.nextElement()
                if (!iface.isUp || iface.isLoopback) continue
                val addrs = iface.inetAddresses
                while (addrs.hasMoreElements()) {
                    val addr = addrs.nextElement()
                    if (addr is Inet4Address && !addr.isLoopbackAddress && addr.isSiteLocalAddress) {
                        val host = addr.hostAddress.orEmpty()
                        if (host.isNotBlank()) return host
                    }
                }
            }
        }
        return ""
    }

    private fun launchApkInstall(path: String) {
        val f = File(path)
        if (!f.exists()) return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !packageManager.canRequestPackageInstalls()) {
            pendingInstallApkPath = path
            val lang = detectOsLanguage()
            AlertDialog.Builder(this)
                .setTitle(StormAndroidL10n.unknownSourcesTitle(lang))
                .setMessage(StormAndroidL10n.unknownSourcesMessage(lang))
                .setPositiveButton(StormAndroidL10n.openSettings(lang)) { _, _ ->
                    val intent = Intent(
                        Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                        Uri.parse("package:$packageName")
                    )
                    runCatching { startActivityForResult(intent, REQ_UNKNOWN_SOURCES) }
                }
                .setNegativeButton(StormAndroidL10n.cancel(lang)) { _, _ ->
                    pendingInstallApkPath = null
                }
                .show()
            return
        }
        pendingInstallApkPath = null
        val uri = StormApkFileProvider.getUriForFile(this, f)
        val inst = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { startActivity(inst) }
    }

    inner class AndroidBridge {
        @JavascriptInterface
        fun setSystemBarsTheme(isLight: Boolean, bgHex: String) {
            runOnUiThread {
                if (!isFinishing && !isDestroyed) {
                    applySystemBarsTheme(isLight, bgHex, persist = true)
                }
            }
        }

        @JavascriptInterface
        fun getLocalIp(): String = resolveLocalIpv4()

        @JavascriptInterface
        fun openExternalBrowser(url: String): Boolean {
            return openHttpsExternalUrl(url)
        }

        @JavascriptInterface
        fun cleanupImportsCache(): Int {
            return runCatching { cleanupStaleImports(activeDataDir()) }.getOrDefault(0)
        }

        @JavascriptInterface
        fun requestAllFilesAccess() {
            showAllFilesRationaleDialog(forceShow = true)
        }

        @JavascriptInterface
        fun retryStartup() {
            runOnUiThread {
                if (!isFinishing && !isDestroyed) {
                    startBackendAsync()
                }
            }
        }

        @JavascriptInterface
        fun onAction(jsonStr: String) {
            runOnUiThread {
                val obj = runCatching { JSONObject(jsonStr) }.getOrNull() ?: return@runOnUiThread
                when (obj.optString("action")) {
                    "pickFiles" -> {
                        pendingPickMode = obj.optString("mode", "convert")
                        launchFilePicker(!SINGLE_PICK_MODES.contains(pendingPickMode))
                    }
                    "pickFolder" -> {
                        pendingFolderTarget = obj.optString("target", "output")
                        launchFolderPicker()
                    }
                    "openExternal" -> {
                        val u = obj.optString("url")
                        if (u.startsWith("https://") || u.startsWith("magnet:")) {
                            runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u))) }
                        }
                    }
                    "openExternalBrowser" -> openHttpsExternalUrl(obj.optString("url"))
                    "setSystemBarsTheme" -> {
                        applySystemBarsTheme(
                            obj.optBoolean("isLight", true),
                            obj.optString("bgHex", ""),
                            persist = true
                        )
                    }
                    "requestAllFilesAccess" -> showAllFilesRationaleDialog(forceShow = true)
                    "cleanupImportsCache" -> {
                        ioExecutor.execute { runCatching { cleanupStaleImports(activeDataDir()) } }
                    }
                    "turnstile" -> showTurnstileDialog(obj.optString("url", "https://rutracker.org/forum/tracker.php?f=1605"))
                    "copyText" -> {
                        val cm = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        cm.setPrimaryClip(ClipData.newPlainText("STORM", obj.optString("text")))
                        Toast.makeText(this@MainActivity, StormAndroidL10n.copied(), Toast.LENGTH_SHORT).show()
                    }
                    "torrentAdd" -> {
                        val onlyArr = obj.optJSONArray("onlyFiles")
                        val onlyInt = if (onlyArr != null && onlyArr.length() > 0) {
                            IntArray(onlyArr.length()) { i -> onlyArr.optInt(i) }
                        } else null
                        val startPaused = obj.optBoolean("startPaused", false)
                        val tId = obj.optString("id")
                        val tMag = obj.optString("magnet")
                        val tSave = obj.optString("saveDir")
                        val tSeed = obj.optBoolean("autoSeed", false)
                        val tPath = obj.optString("torrentPath", "")
                        val tTitle = obj.optString("title", "")
                        ioExecutor.execute {
                            val dataDir = activeDataDir()
                            AndroidTorrentEngine.addMagnet(
                                tId, tMag, tSave, tSeed, dataDir, onlyInt, tPath, startPaused, tTitle,
                            )
                            if (!startPaused) {
                                runOnUiThread {
                                    if (!isFinishing && !isDestroyed) ensureBackgroundServiceRunning()
                                }
                            }
                        }
                    }
                    "torrentAction" -> {
                        val cmd = obj.optString("cmd")
                        AndroidTorrentEngine.action(cmd, obj.optString("id"))
                        if (cmd == "resume" || cmd == "resume_all") {
                            ensureBackgroundServiceRunning()
                        }
                    }
                    "ensureBackgroundService" -> ensureBackgroundServiceRunning()
                    "torrentLimits" -> {
                        val dlBps = obj.optInt("dlBps", 0)
                        val ulBps = obj.optInt("ulBps", 0)
                        val mode = obj.optString("mode", "")
                        if (obj.has("reserveMbps")) {
                            val effDl = if (dlBps == 0 && mode.equals("AutoHeadroom", ignoreCase = true)) -1 else dlBps
                            AndroidTorrentEngine.setLimitsWithReserve(effDl, ulBps, obj.optDouble("reserveMbps", 0.0))
                        } else if (mode.equals("AutoHeadroom", ignoreCase = true)) {
                            val effDl = if (dlBps == 0) -1 else dlBps
                            AndroidTorrentEngine.setLimitsWithReserve(effDl, ulBps, 2.0)
                        } else if (dlBps < 0) {
                            AndroidTorrentEngine.setLimitsWithReserve(dlBps, ulBps, 2.0)
                        } else {
                            AndroidTorrentEngine.setLimits(dlBps, ulBps)
                        }
                    }
                    "extractArchive" -> {
                        val src = obj.optString("path")
                        val dst = obj.optString("destDir")
                        ioExecutor.execute {
                            val res = AndroidArchiveExtractor.extract(src, dst)
                            if (res.isSuccess) {
                                val arr = JSONArray()
                                res.getOrNull()?.forEach { arr.put(it) }
                                RustCore.onFilesPicked(arr.toString(), "convert")
                            }
                        }
                    }
                    "installApk" -> launchApkInstall(obj.optString("path"))
                    "sharePath" -> {
                        val path = obj.optString("path")
                        val f = File(path)
                        if (f.exists()) {
                            val cm = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                            cm.setPrimaryClip(ClipData.newPlainText("STORM", f.absolutePath))
                            Toast.makeText(this@MainActivity, f.absolutePath, Toast.LENGTH_SHORT).show()
                        }
                    }
                    "fullscreen" -> applyImmersiveFullscreen()
                    "minimizeToBack" -> moveTaskToBack(true)
                }
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun showTurnstileDialog(url: String) {
        val parsedInitial = runCatching { Uri.parse(url) }.getOrNull()
        val expectedHost = parsedInitial?.host?.lowercase(Locale.US).orEmpty()
        if (!url.startsWith("https://", ignoreCase = true) || expectedHost.isEmpty()) {
            return
        }
        val lang = detectOsLanguage()
        val wv = WebView(this)
        wv.settings.javaScriptEnabled = true
        wv.settings.domStorageEnabled = true
        CookieManager.getInstance().setAcceptThirdPartyCookies(wv, true)
        val dialog = AlertDialog.Builder(this)
            .setTitle(StormAndroidL10n.cfTitle(lang))
            .setView(wv)
            .setNeutralButton(StormAndroidL10n.openInBrowser(lang)) { _, _ ->
                openHttpsExternalUrl(url)
            }
            .setNegativeButton(StormAndroidL10n.close(lang), null)
            .create()
        wv.webViewClient = object : WebViewClient() {
            override fun onPageFinished(view: WebView?, curUrl: String?) {
                val activeUrl = curUrl ?: return
                val curUri = runCatching { Uri.parse(activeUrl) }.getOrNull() ?: return
                val curHost = curUri.host?.lowercase(Locale.US).orEmpty()
                val isHttps = curUri.scheme.equals("https", ignoreCase = true)
                val hostOk = curHost == expectedHost
                    || curHost.endsWith(".$expectedHost")
                    || curHost == "rutracker.org"
                    || curHost.endsWith(".rutracker.org")
                    || curHost == "rutracker.net"
                    || curHost.endsWith(".rutracker.net")
                    || curHost == "rutracker.nl"
                    || curHost.endsWith(".rutracker.nl")
                if (!isHttps || !hostOk) return
                val cookies = CookieManager.getInstance().getCookie(activeUrl) ?: ""
                if (cookies.contains("cf_clearance=")) {
                    RustCore.onTurnstileCookies(cookies, wv.settings.userAgentString ?: "")
                    Toast.makeText(this@MainActivity, StormAndroidL10n.cfSaved(lang), Toast.LENGTH_SHORT).show()
                    dialog.dismiss()
                }
            }
        }
        wv.loadUrl(url)
        dialog.setOnDismissListener {
            runCatching {
                wv.stopLoading()
                (wv.parent as? android.view.ViewGroup)?.removeView(wv)
                wv.removeAllViews()
                wv.destroy()
            }
        }
        dialog.show()
    }

    private fun resolveTreeUriRaw(treeUri: Uri): File? {
        return runCatching {
            val docId = DocumentsContract.getTreeDocumentId(treeUri)
            if (docId.startsWith("raw:", ignoreCase = true)) {
                return File(docId.substring(4))
            }
            val parts = docId.split(":", limit = 2)
            if (parts.size == 2) {
                if (parts[0].equals("primary", ignoreCase = true)) {
                    File(Environment.getExternalStorageDirectory(), parts[1])
                } else {
                    File("/storage/${parts[0]}/${parts[1]}")
                }
            } else {
                null
            }
        }.getOrNull()
    }

    private fun resolveTreeUriToDirectory(treeUri: Uri, requireWritable: Boolean = true): File? {
        val candidate = resolveTreeUriRaw(treeUri) ?: return null
        if (requireWritable) {
            return if (isDirWritable(candidate)) candidate else null
        }
        return if (candidate.isDirectory && candidate.canRead()) candidate else null
    }

    private fun resolveDocumentUriToFile(uri: Uri): File? {
        return runCatching {
            if (uri.scheme.equals("file", ignoreCase = true)) {
                val f = File(uri.path ?: return null)
                if (f.exists() && f.canRead()) return f
            }
            if (DocumentsContract.isDocumentUri(this, uri)) {
                val docId = DocumentsContract.getDocumentId(uri)
                if (docId.startsWith("raw:", ignoreCase = true)) {
                    val f = File(docId.substring(4))
                    if (f.exists() && f.canRead()) return f
                }
                val parts = docId.split(":", limit = 2)
                if (parts.size == 2) {
                    val candidate = if (parts[0].equals("primary", ignoreCase = true)) {
                        File(Environment.getExternalStorageDirectory(), parts[1])
                    } else {
                        File("/storage/${parts[0]}/${parts[1]}")
                    }
                    if (candidate.exists() && candidate.canRead()) return candidate
                }
            }
            null
        }.getOrNull()
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == REQ_UNKNOWN_SOURCES) {
            val apkPath = pendingInstallApkPath
            if (apkPath != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && packageManager.canRequestPackageInstalls()) {
                launchApkInstall(apkPath)
            }
            return
        }
        if (resultCode != RESULT_OK || data == null) return
        if (requestCode == REQ_PICK_FILES) {
            val uris = mutableListOf<Uri>()
            val clip = data.clipData
            if (clip != null) {
                for (i in 0 until clip.itemCount) {
                    clip.getItemAt(i).uri?.let { uris.add(it) }
                }
            } else {
                data.data?.let { uris.add(it) }
            }
            if (uris.isEmpty()) return
            val modeSnap = pendingPickMode
            // Resolve directly (zero copy) first; only fall back to background streaming copy when needed
            Toast.makeText(this, StormAndroidL10n.importing(), Toast.LENGTH_SHORT).show()
            ioExecutor.execute {
                val out = JSONArray()
                for (u in uris) {
                    val direct = resolveDocumentUriToFile(u)
                    val resolvedPath = direct?.absolutePath ?: copyUriToCache(u)
                    if (!resolvedPath.isNullOrBlank()) out.put(resolvedPath)
                }
                if (out.length() > 0) {
                    runOnUiThread { RustCore.onFilesPicked(out.toString(), modeSnap) }
                }
            }
        } else if (requestCode == REQ_PICK_FOLDER) {
            val uri = data.data ?: return
            runCatching {
                contentResolver.takePersistableUriPermission(
                    uri,
                    Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                )
            }
            val lang = detectOsLanguage()
            val targetSnap = pendingFolderTarget
            ioExecutor.execute {
                val rawDir = resolveTreeUriRaw(uri)
                val requireWritable = targetSnap != "catalog"
                val resolved = resolveTreeUriToDirectory(uri, requireWritable = requireWritable)
                runOnUiThread {
                    if (isFinishing || isDestroyed) return@runOnUiThread
                    if (resolved == null) {
                        val warnMsg = if (rawDir != null && Build.VERSION.SDK_INT <= Build.VERSION_CODES.Q && isSecondarySdPath(rawDir)) {
                            StormAndroidL10n.secondarySdReadOnly(lang)
                        } else {
                            StormAndroidL10n.safFolderUnresolvable(lang)
                        }
                        Toast.makeText(this, warnMsg, Toast.LENGTH_LONG).show()
                        return@runOnUiThread
                    }
                    if (Build.VERSION.SDK_INT <= Build.VERSION_CODES.Q && isSecondarySdPath(resolved)) {
                        Toast.makeText(this, StormAndroidL10n.secondarySdReadOnly(lang), Toast.LENGTH_LONG).show()
                    }
                    RustCore.onFolderPicked(resolved.absolutePath, targetSnap)
                }
            }
        }
    }

    private fun copyUriToCache(uri: Uri): String? {
        var name = "imported_${System.currentTimeMillis()}"
        var sourceSize = -1L
        contentResolver.query(
            uri,
            arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE),
            null,
            null,
            null
        )?.use { c ->
            if (c.moveToFirst()) {
                val nameIdx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (nameIdx >= 0 && !c.isNull(nameIdx)) {
                    val raw = c.getString(nameIdx) ?: ""
                    val safe = File(raw.replace('\\', '/')).name.trim()
                    if (safe.isNotEmpty() && safe != "." && safe != "..") {
                        name = safe
                    }
                }
                val sizeIdx = c.getColumnIndex(OpenableColumns.SIZE)
                if (sizeIdx >= 0 && !c.isNull(sizeIdx)) {
                    sourceSize = c.getLong(sizeIdx)
                }
            }
        }
        if (sourceSize <= 0L) {
            sourceSize = runCatching {
                contentResolver.openAssetFileDescriptor(uri, "r")?.use { it.length } ?: -1L
            }.getOrDefault(-1L)
        }
        val importsDir = File(activeDataDir(), "imports").apply { mkdirs() }
        if (sourceSize > 0L) {
            val cacheAvail = StatFs(cacheDir.absolutePath).availableBytes
            val destAvail = runCatching { StatFs(importsDir.absolutePath).availableBytes }.getOrDefault(cacheAvail)
            val avail = minOf(cacheAvail, destAvail)
            val required = sourceSize + COPY_HEADROOM_BYTES
            if (avail <= required) {
                val needMb = (required / (1024L * 1024L)) + 1L
                val availMb = avail / (1024L * 1024L)
                val errMsg = StormAndroidL10n.insufficientSpace(detectOsLanguage(), name, needMb, availMb)
                Log.e(TAG, errMsg)
                runOnUiThread {
                    if (!isFinishing && !isDestroyed) {
                        Toast.makeText(this, errMsg, Toast.LENGTH_LONG).show()
                    }
                }
                return null
            }
        }
        val dest = File(importsDir, name)
        return runCatching {
            contentResolver.openInputStream(uri)?.use { input ->
                FileOutputStream(dest).use { output -> input.copyTo(output) }
            } ?: return null
            dest.absolutePath
        }.onFailure {
            runCatching { if (dest.exists()) dest.delete() }
        }.getOrNull()
    }

    override fun onResume() {
        super.onResume()
        ioExecutor.execute { runCatching { syncActiveDataDirIfChanged() } }
        window.decorView.post { if (!isFinishing && !isDestroyed) applyImmersiveFullscreen() }
    }

    private fun formatCssPx(px: Float): String {
        val clamped = if (px.isFinite() && px > 0f) px else 0f
        return String.format(Locale.US, "%.2f", clamped)
    }

    private fun detachLegacyImeListener() {
        val existing = legacyImeLayoutListener ?: return
        legacyImeLayoutListener = null
        runCatching {
            window.decorView.viewTreeObserver.removeOnGlobalLayoutListener(existing)
        }
    }

    private fun setupInsetsListener() {
        ViewCompat.setOnApplyWindowInsetsListener(webView) { v, insets ->
            val density = resources.displayMetrics.density.coerceAtLeast(1f)
            val imeBottom = insets.getInsets(WindowInsetsCompat.Type.ime()).bottom
            val cutout = insets.getInsets(WindowInsetsCompat.Type.displayCutout())
            val sysBars = insets.getInsets(WindowInsetsCompat.Type.systemBars())

            val imeCss = formatCssPx(imeBottom / density)
            val topCss = formatCssPx(maxOf(cutout.top, sysBars.top) / density)
            val botCss = formatCssPx(maxOf(cutout.bottom, sysBars.bottom) / density)
            val leftCss = formatCssPx(maxOf(cutout.left, sysBars.left) / density)
            val rightCss = formatCssPx(maxOf(cutout.right, sysBars.right) / density)

            val changed = (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R && imeCss != lastImeInsetCss) ||
                topCss != lastCutoutTopCss ||
                botCss != lastCutoutBottomCss ||
                leftCss != lastCutoutLeftCss ||
                rightCss != lastCutoutRightCss
            if (changed) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R || imeBottom > 0) {
                    lastImeInsetCss = imeCss
                }
                lastCutoutTopCss = topCss
                lastCutoutBottomCss = botCss
                lastCutoutLeftCss = leftCss
                lastCutoutRightCss = rightCss
                injectViewportInsetsJs(force = false)
            }
            ViewCompat.onApplyWindowInsets(v, insets)
        }

        // Reliable IME inset fallback on API 21-29 where WindowInsetsCompat.Type.ime() is unavailable/inconsistent
        detachLegacyImeListener()
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            val rect = Rect()
            val listener = ViewTreeObserver.OnGlobalLayoutListener {
                if (isFinishing || isDestroyed) return@OnGlobalLayoutListener
                val decor = window.decorView
                decor.getWindowVisibleDisplayFrame(rect)
                val rootHeight = decor.rootView.height
                if (rootHeight <= 0) return@OnGlobalLayoutListener
                val keypadHeight = rootHeight - rect.bottom
                val imePx = if (keypadHeight > rootHeight * 0.15) keypadHeight else 0
                val density = resources.displayMetrics.density.coerceAtLeast(1f)
                val imeCss = formatCssPx(imePx / density)
                if (imeCss != lastImeInsetCss) {
                    lastImeInsetCss = imeCss
                    injectViewportInsetsJs(force = false)
                }
            }
            legacyImeLayoutListener = listener
            window.decorView.viewTreeObserver.addOnGlobalLayoutListener(listener)
        }
    }

    private fun injectViewportInsetsJs(force: Boolean) {
        if (!::webView.isInitialized || !webPageLoaded) return
        val imeVal = if (lastImeInsetCss.isEmpty()) "0.00" else lastImeInsetCss
        val topVal = if (lastCutoutTopCss.isEmpty()) "0.00" else lastCutoutTopCss
        val botVal = if (lastCutoutBottomCss.isEmpty()) "0.00" else lastCutoutBottomCss
        val leftVal = if (lastCutoutLeftCss.isEmpty()) "0.00" else lastCutoutLeftCss
        val rightVal = if (lastCutoutRightCss.isEmpty()) "0.00" else lastCutoutRightCss
        if (!force &&
            lastImeInsetCss.isEmpty() &&
            lastCutoutTopCss.isEmpty() &&
            lastCutoutBottomCss.isEmpty() &&
            lastCutoutLeftCss.isEmpty() &&
            lastCutoutRightCss.isEmpty()
        ) {
            return
        }
        val js = "(function(){var r=document.documentElement;if(!r)return;" +
            "r.style.setProperty('--ime-inset','${imeVal}px');" +
            "r.style.setProperty('--cutout-top','${topVal}px');" +
            "r.style.setProperty('--cutout-bottom','${botVal}px');" +
            "r.style.setProperty('--cutout-left','${leftVal}px');" +
            "r.style.setProperty('--cutout-right','${rightVal}px');})();"
        webView.post {
            if (!isFinishing && !isDestroyed) {
                webView.evaluateJavascript(js, null)
            }
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            applyImmersiveFullscreen()
        }
    }

    private fun applyImmersiveFullscreen() {
        val decor = window.peekDecorView() ?: return
        @Suppress("DEPRECATION")
        run {
            window.statusBarColor = currentSystemBarsBgColor
            window.navigationBarColor = currentSystemBarsBgColor
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
            window.isStatusBarContrastEnforced = false
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            window.attributes = window.attributes.apply {
                layoutInDisplayCutoutMode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
                } else {
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
                }
            }
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            runCatching {
                window.setDecorFitsSystemWindows(false)
                (decor.windowInsetsController ?: window.insetsController)?.let { ctrl ->
                    ctrl.systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                    ctrl.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
                }
            }
        } else {
            @Suppress("DEPRECATION")
            var flags = (
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or
                    View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                    View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or
                    View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
                    View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
                    View.SYSTEM_UI_FLAG_FULLSCREEN
                )
            if (currentSystemBarsLight && Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                @Suppress("DEPRECATION")
                flags = flags or View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
            }
            if (currentSystemBarsLight && Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                @Suppress("DEPRECATION")
                flags = flags or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
            }
            @Suppress("DEPRECATION")
            decor.systemUiVisibility = flags
        }
        runCatching {
            val controller = WindowInsetsControllerCompat(window, decor)
            controller.isAppearanceLightStatusBars = currentSystemBarsLight
            controller.isAppearanceLightNavigationBars = currentSystemBarsLight
        }
        if (::webView.isInitialized) {
            ViewCompat.requestApplyInsets(webView)
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        handleBackNavigation()
    }

    private fun handleMemoryPressure() {
        if (::webView.isInitialized) {
            webView.clearCache(false)
            if (webPageLoaded) {
                webView.evaluateJavascript(
                    "if(window.__stormOnLowMemory)window.__stormOnLowMemory();",
                    null
                )
            }
        }
        ioExecutor.execute {
            runCatching { RustCore.trimMemoryCaches() }
            runCatching { cleanupStaleImports(activeDataDir()) }
        }
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        @Suppress("DEPRECATION")
        val underPressure = level >= TRIM_MEMORY_MODERATE ||
            level == TRIM_MEMORY_RUNNING_MODERATE ||
            level == TRIM_MEMORY_RUNNING_LOW ||
            level == TRIM_MEMORY_RUNNING_CRITICAL
        if (underPressure) {
            handleMemoryPressure()
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onLowMemory() {
        super.onLowMemory()
        handleMemoryPressure()
    }

    override fun onDestroy() {
        detachLegacyImeListener()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val cb = backInvokedCallback as? OnBackInvokedCallback
            if (cb != null) {
                runCatching { onBackInvokedDispatcher.unregisterOnBackInvokedCallback(cb) }
            }
            backInvokedCallback = null
        }
        ioExecutor.shutdownNow()
        if (::webView.isInitialized) {
            runCatching {
                webView.stopLoading()
                webView.removeJavascriptInterface("StormAndroid")
                (webView.parent as? ViewGroup)?.removeView(webView)
                webView.removeAllViews()
                webView.destroy()
            }
        }
        super.onDestroy()
    }
}
