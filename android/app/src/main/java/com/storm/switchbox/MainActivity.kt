package com.storm.switchbox

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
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
import android.provider.OpenableColumns
import android.provider.Settings
import android.view.View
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
import android.widget.Toast
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.util.Locale

class MainActivity : Activity() {

    companion object {
        private const val REQ_PICK_FILES = 2001
        private const val REQ_PICK_FOLDER = 2002
        private const val REQ_NOTIFY = 1002
    }

    private lateinit var webView: WebView
    private var serverPort: Int = 0
    private var sessionToken: String = ""
    private var pendingPickMode: String = "convert"
    private var pendingFolderTarget: String = "output"

    private val stormRoot: File
        get() = File(Environment.getExternalStorageDirectory(), "STORM SWITCH BOX")

    private fun hasAllFilesAccess(): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            Environment.isExternalStorageManager()
        } else {
            checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
        }
    }

    private fun activeDataDir(): File {
        return if (hasAllFilesAccess()) {
            stormRoot.apply { mkdirs() }
        } else {
            File(filesDir, "storm_switch_box").apply { mkdirs() }
        }
    }

    private fun detectOsLanguage(): String {
        val loc = Locale.getDefault().language.lowercase(Locale.ROOT)
        return when (loc) {
            "de", "en", "es", "fr", "it", "vi", "be", "ru", "uk", "ur", "ar", "hi", "bn", "ja", "zh" -> loc
            "pt" -> "pt-BR"
            else -> "en"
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
        }

        val dataDir = activeDataDir()
        val endpoint = RustCore.startServer(dataDir.absolutePath, detectOsLanguage())
        val parts = endpoint.split(":", limit = 2)
        serverPort = parts.getOrNull(0)?.toIntOrNull() ?: 0
        sessionToken = parts.getOrNull(1) ?: ""

        // Start foreground service so background queue processing continues when switching apps
        val fgsIntent = Intent(this, StormBackgroundService::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(fgsIntent)
        } else {
            startService(fgsIntent)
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
        ws.loadWithOverviewMode = true

        CookieManager.getInstance().setAcceptCookie(true)
        val originPrefix = "http://127.0.0.1:$serverPort/"
        webView.webChromeClient = WebChromeClient()
        webView.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
                val u = request?.url?.toString() ?: return false
                if (u.startsWith(originPrefix) || u == "about:blank") return false
                if (u.startsWith("https://") || u.startsWith("http://")) {
                    runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u))) }
                }
                return true
            }
        }
        webView.addJavascriptInterface(AndroidBridge(), "StormAndroid")
        setContentView(webView)
        applyImmersiveFullscreen()
        window.decorView.post { if (!isFinishing && !isDestroyed) applyImmersiveFullscreen() }
        webView.loadUrl("http://127.0.0.1:$serverPort/?token=$sessionToken")

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R && !hasAllFilesAccess()) {
            runCatching {
                startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName")))
            }
        }
    }

    inner class AndroidBridge {
        @JavascriptInterface
        fun onAction(jsonStr: String) {
            runOnUiThread {
                val obj = runCatching { JSONObject(jsonStr) }.getOrNull() ?: return@runOnUiThread
                when (obj.optString("action")) {
                    "pickFiles" -> {
                        pendingPickMode = obj.optString("mode", "convert")
                        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                            addCategory(Intent.CATEGORY_OPENABLE)
                            type = "*/*"
                            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, pendingPickMode != "keys")
                        }
                        startActivityForResult(intent, REQ_PICK_FILES)
                    }
                    "pickFolder" -> {
                        pendingFolderTarget = obj.optString("target", "output")
                        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
                        startActivityForResult(intent, REQ_PICK_FOLDER)
                    }
                    "openExternal" -> {
                        val u = obj.optString("url")
                        if (u.startsWith("https://") || u.startsWith("http://")) {
                            runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u))) }
                        }
                    }
                    "turnstile" -> showTurnstileDialog(obj.optString("url", "https://rutracker.org/forum/tracker.php?f=1605"))
                    "copyText" -> {
                        val cm = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        cm.setPrimaryClip(ClipData.newPlainText("STORM", obj.optString("text")))
                        Toast.makeText(this@MainActivity, "Copied", Toast.LENGTH_SHORT).show()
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
                }
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun showTurnstileDialog(url: String) {
        val wv = WebView(this)
        wv.settings.javaScriptEnabled = true
        wv.settings.domStorageEnabled = true
        CookieManager.getInstance().setAcceptThirdPartyCookies(wv, true)
        val dialog = AlertDialog.Builder(this)
            .setTitle("Cloudflare Verification")
            .setView(wv)
            .setNegativeButton("Close", null)
            .create()
        wv.webViewClient = object : WebViewClient() {
            override fun onPageFinished(view: WebView?, curUrl: String?) {
                val cookies = CookieManager.getInstance().getCookie(curUrl ?: url) ?: ""
                if (cookies.contains("cf_clearance=")) {
                    RustCore.onTurnstileCookies(cookies, wv.settings.userAgentString ?: "")
                    Toast.makeText(this@MainActivity, "Cloudflare cookies saved", Toast.LENGTH_SHORT).show()
                    dialog.dismiss()
                }
            }
        }
        wv.loadUrl(url)
        dialog.show()
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK || data == null) return
        if (requestCode == REQ_PICK_FILES) {
            val out = JSONArray()
            val clip = data.clipData
            if (clip != null) {
                for (i in 0 until clip.itemCount) {
                    copyUriToCache(clip.getItemAt(i).uri)?.let { out.put(it) }
                }
            } else {
                data.data?.let { copyUriToCache(it)?.let { p -> out.put(p) } }
            }
            if (out.length() > 0) {
                RustCore.onFilesPicked(out.toString(), pendingPickMode)
            }
        } else if (requestCode == REQ_PICK_FOLDER) {
            val uri = data.data ?: return
            val docPath = uri.path ?: return
            val clean = if (docPath.contains("primary:")) {
                File(Environment.getExternalStorageDirectory(), docPath.substringAfter("primary:")).absolutePath
            } else {
                activeDataDir().absolutePath
            }
            RustCore.onFolderPicked(clean, pendingFolderTarget)
        }
    }

    private fun copyUriToCache(uri: Uri): String? {
        var name = "imported_${System.currentTimeMillis()}"
        contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) name = c.getString(0) ?: name
        }
        val dest = File(activeDataDir(), "imports/$name")
        dest.parentFile?.mkdirs()
        return runCatching {
            contentResolver.openInputStream(uri)?.use { input ->
                FileOutputStream(dest).use { output -> input.copyTo(output) }
            }
            dest.absolutePath
        }.getOrNull()
    }

    override fun onResume() {
        super.onResume()
        window.decorView.post { if (!isFinishing && !isDestroyed) applyImmersiveFullscreen() }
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
    }

    override fun onBackPressed() {
        moveTaskToBack(true) // Keep foreground processing alive when backing out
    }
}
