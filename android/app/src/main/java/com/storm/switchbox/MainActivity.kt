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
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.os.StatFs
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import android.provider.Settings
import android.util.Log
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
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
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.util.Locale
import java.util.concurrent.Executors

class MainActivity : Activity() {

    companion object {
        private const val TAG = "MainActivity"
        private const val REQ_STORAGE = 1001
        private const val REQ_NOTIFY = 1002
        private const val REQ_PICK_FILES = 2001
        private const val REQ_PICK_FOLDER = 2002
        private const val COPY_HEADROOM_BYTES = 64L * 1024L * 1024L
        private val SINGLE_PICK_MODES = setOf(
            "keys", "keys_switch2", "keys_s2_title", "keys_3ds",
            "icon", "audio", "torrent", "inspector", "control_in",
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
    private val ioExecutor = Executors.newSingleThreadExecutor()
    @Volatile private var currentDataDirPath: String = ""
    @Volatile private var webPageLoaded: Boolean = false
    private var pendingIncomingIntent: Intent? = null
    private var lastImeInsetCss: String = ""
    private var lastCutoutTopCss: String = ""
    private var lastCutoutBottomCss: String = ""

    private val stormRoot: File
        get() = File(Environment.getExternalStorageDirectory(), "STORM SWITCH BOX")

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
        val am = getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager ?: return false
        return am.isLowRamDevice || am.memoryClass <= 128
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

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT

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
                requestPermissions(missing.toTypedArray(), REQ_STORAGE)
            }
        }

        AndroidSecretStore.init(applicationContext)
        AndroidTorrentEngine.setOnActiveWorkListener { ensureBackgroundServiceRunning() }
        if (extractIntentUris(intent).isNotEmpty()) {
            pendingIncomingIntent = intent
        }

        webView = WebView(this)
        webView.setBackgroundColor(Color.parseColor("#0D0B18"))
        val ws = webView.settings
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
        ws.textZoom = 100

        CookieManager.getInstance().setAcceptCookie(true)
        webView.webChromeClient = WebChromeClient()
        webView.webViewClient = object : WebViewClient() {
            private fun isAllowedOrigin(u: String): Boolean {
                val port = serverPort
                if (u == "about:blank") return true
                return port > 0 && u.startsWith("http://127.0.0.1:$port/")
            }
            override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
                val u = request?.url?.toString() ?: return false
                if (isAllowedOrigin(u)) return false
                if (u.startsWith("https://") || u.startsWith("http://")) {
                    runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u))) }
                }
                return true
            }
            @Suppress("DEPRECATION")
            override fun shouldOverrideUrlLoading(view: WebView?, url: String?): Boolean {
                val u = url ?: return false
                if (isAllowedOrigin(u)) return false
                if (u.startsWith("https://") || u.startsWith("http://")) {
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
        }
        webView.addJavascriptInterface(AndroidBridge(), "StormAndroid")
        setupInsetsListener()
        setContentView(webView)
        applyImmersiveFullscreen()
        window.decorView.post { if (!isFinishing && !isDestroyed) applyImmersiveFullscreen() }

        // Move data migration, forwarder asset extraction, and Rust server startup off the UI thread
        ioExecutor.execute {
            runCatching {
                RustCore.setSecretsDir(AndroidSecretStore.getSecretsDir())
                val dataDir = activeDataDir()
                if (hasAllFilesAccess()) {
                    migrateMissingDataDir(File(filesDir, "storm_switch_box"), dataDir)
                }
                currentDataDirPath = dataDir.absolutePath
                extractForwarderAssets(dataDir)
                val endpoint = RustCore.startServer(dataDir.absolutePath, detectOsLanguage())
                nativeRegisterExtractor()
                val parts = endpoint.split(":", limit = 2)
                val port = parts.getOrNull(0)?.toIntOrNull() ?: 0
                val token = parts.getOrNull(1) ?: ""
                serverPort = port
                sessionToken = token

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
                    if (!isFinishing && !isDestroyed && ::webView.isInitialized && port > 0) {
                        webView.loadUrl("http://127.0.0.1:$port/?token=$token")
                    }
                }
            }.onFailure { err ->
                Log.e(TAG, "Background startup failed", err)
            }
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R && !hasAllFilesAccess()) {
            runCatching {
                startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName")))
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
            syncActiveDataDirIfChanged()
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
        val openDoc = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, allowMultiple)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        try {
            startActivityForResult(openDoc, REQ_PICK_FILES)
            return
        } catch (_: Throwable) {
            // Fallback 1: ACTION_GET_CONTENT for MIUI / Redmi / custom ROMs lacking DocumentsUI (Issue #3)
        }
        val getContent = Intent(Intent.ACTION_GET_CONTENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, allowMultiple)
        }
        try {
            startActivityForResult(Intent.createChooser(getContent, StormAndroidL10n.pickFiles()), REQ_PICK_FILES)
            return
        } catch (_: Throwable) {
            // Fallback 2: Built-in native multi-select file browser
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
        } catch (_: Throwable) {
            // Fallback for devices without DocumentsUI / SAF (Redmi 10C / MIUI)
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

        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(24, 16, 24, 8)
        }
        val pathText = TextView(this).apply {
            textSize = 12f
            setPadding(0, 0, 0, 12)
        }
        val rootsRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.START
        }
        val listWrap = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val scroll = ScrollView(this).apply { addView(listWrap) }

        container.addView(rootsRow)
        container.addView(pathText)
        container.addView(scroll, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 780))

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
                    setPadding(8, 24, 8, 24)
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
                        text = "${f.name} (${f.length() / (1024 * 1024)} MB)"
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

        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(24, 16, 24, 8)
        }
        val pathText = TextView(this).apply {
            textSize = 12f
            setPadding(0, 0, 0, 12)
        }
        val rootsRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val listView = ListView(this)
        container.addView(rootsRow)
        container.addView(pathText)
        container.addView(listView, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 760))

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
                RustCore.onFolderPicked(currentDir.absolutePath, pendingFolderTarget)
            }
            .setNegativeButton(StormAndroidL10n.cancel(lang), null)
            .show()
        render()
    }

    inner class AndroidBridge {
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
                        if (u.startsWith("https://") || u.startsWith("http://") || u.startsWith("magnet:")) {
                            runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u))) }
                        }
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
                        AndroidTorrentEngine.addMagnet(
                            obj.optString("id"),
                            obj.optString("magnet"),
                            obj.optString("saveDir"),
                            obj.optBoolean("autoSeed", false),
                            activeDataDir(),
                            onlyInt,
                            obj.optString("torrentPath", ""),
                            startPaused,
                            obj.optString("title", ""),
                        )
                        if (!startPaused) {
                            ensureBackgroundServiceRunning()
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
                    "installApk" -> {
                        val path = obj.optString("path")
                        val f = File(path)
                        if (f.exists()) {
                            val uri = StormApkFileProvider.getUriForFile(this@MainActivity, f)
                            val inst = Intent(Intent.ACTION_VIEW).apply {
                                setDataAndType(uri, "application/vnd.android.package-archive")
                                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
                            }
                            runCatching { startActivity(inst) }
                        }
                    }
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
        val lang = detectOsLanguage()
        val wv = WebView(this)
        wv.settings.javaScriptEnabled = true
        wv.settings.domStorageEnabled = true
        CookieManager.getInstance().setAcceptThirdPartyCookies(wv, true)
        val dialog = AlertDialog.Builder(this)
            .setTitle(StormAndroidL10n.cfTitle(lang))
            .setView(wv)
            .setNegativeButton(StormAndroidL10n.close(lang), null)
            .create()
        wv.webViewClient = object : WebViewClient() {
            override fun onPageFinished(view: WebView?, curUrl: String?) {
                val cookies = CookieManager.getInstance().getCookie(curUrl ?: url) ?: ""
                if (cookies.contains("cf_clearance=")) {
                    RustCore.onTurnstileCookies(cookies, wv.settings.userAgentString ?: "")
                    Toast.makeText(this@MainActivity, StormAndroidL10n.cfSaved(lang), Toast.LENGTH_SHORT).show()
                    dialog.dismiss()
                }
            }
        }
        wv.loadUrl(url)
        dialog.show()
    }

    private fun resolveTreeUriToDirectory(treeUri: Uri): File? {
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
            val resolved = resolveTreeUriToDirectory(uri)
            val clean = resolved?.absolutePath ?: activeDataDir().absolutePath
            RustCore.onFolderPicked(clean, pendingFolderTarget)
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
                val errMsg = "Insufficient free space for $name (need ${needMb} MiB, available ${availMb} MiB)"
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
        syncActiveDataDirIfChanged()
        window.decorView.post { if (!isFinishing && !isDestroyed) applyImmersiveFullscreen() }
    }

    private fun formatCssPx(px: Float): String {
        val clamped = if (px.isFinite() && px > 0f) px else 0f
        return String.format(Locale.US, "%.2f", clamped)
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

            if (imeCss != lastImeInsetCss || topCss != lastCutoutTopCss || botCss != lastCutoutBottomCss) {
                lastImeInsetCss = imeCss
                lastCutoutTopCss = topCss
                lastCutoutBottomCss = botCss
                injectViewportInsetsJs(force = false)
            }
            ViewCompat.onApplyWindowInsets(v, insets)
        }
    }

    private fun injectViewportInsetsJs(force: Boolean) {
        if (!::webView.isInitialized || !webPageLoaded) return
        val imeVal = if (lastImeInsetCss.isEmpty()) "0.00" else lastImeInsetCss
        val topVal = if (lastCutoutTopCss.isEmpty()) "0.00" else lastCutoutTopCss
        val botVal = if (lastCutoutBottomCss.isEmpty()) "0.00" else lastCutoutBottomCss
        if (!force && lastImeInsetCss.isEmpty() && lastCutoutTopCss.isEmpty() && lastCutoutBottomCss.isEmpty()) {
            return
        }
        val js = "(function(){var r=document.documentElement;if(!r)return;" +
            "r.style.setProperty('--ime-inset','${imeVal}px');" +
            "r.style.setProperty('--cutout-top','${topVal}px');" +
            "r.style.setProperty('--cutout-bottom','${botVal}px');})();"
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
            window.statusBarColor = Color.TRANSPARENT
            window.navigationBarColor = Color.TRANSPARENT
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
            decor.systemUiVisibility = (
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or
                    View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                    View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or
                    View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
                    View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
                    View.SYSTEM_UI_FLAG_FULLSCREEN
            )
        }
        if (::webView.isInitialized) {
            ViewCompat.requestApplyInsets(webView)
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (::webView.isInitialized) {
            webView.evaluateJavascript("window.__stormOnBack ? window.__stormOnBack() : 'root'") { res ->
                if (res == null || res.contains("root")) {
                    moveTaskToBack(true)
                }
            }
        } else {
            moveTaskToBack(true)
        }
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        if (!::webView.isInitialized) return
        @Suppress("DEPRECATION")
        val underPressure = level >= TRIM_MEMORY_MODERATE ||
            level == TRIM_MEMORY_RUNNING_MODERATE ||
            level == TRIM_MEMORY_RUNNING_LOW ||
            level == TRIM_MEMORY_RUNNING_CRITICAL
        if (underPressure) {
            webView.clearCache(false)
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onLowMemory() {
        super.onLowMemory()
        if (::webView.isInitialized) {
            webView.clearCache(false)
        }
    }

    override fun onDestroy() {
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
