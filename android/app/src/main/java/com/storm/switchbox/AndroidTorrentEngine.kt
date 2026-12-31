package com.storm.switchbox

import org.json.JSONArray
import org.json.JSONObject
import org.libtorrent4j.AlertListener
import org.libtorrent4j.Priority
import org.libtorrent4j.SessionManager
import org.libtorrent4j.SessionParams
import org.libtorrent4j.SettingsPack
import org.libtorrent4j.Sha1Hash
import org.libtorrent4j.TorrentFlags
import org.libtorrent4j.TorrentHandle
import org.libtorrent4j.TorrentInfo
import org.libtorrent4j.alerts.Alert
import org.libtorrent4j.alerts.AlertType
import org.libtorrent4j.alerts.MetadataReceivedAlert
import org.libtorrent4j.swig.settings_pack
import java.io.File
import java.io.FileOutputStream
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicLong

/**
 * Android BitTorrent engine backed by libtorrent4j 2.1.0-31 (matching 9.0.1 RuTrackerCloudEngine).
 * Supports MSE/PE RC4 encryption, DHT/LSD/UPnP/NAT-PMP, async selective files on METADATA_RECEIVED,
 * dynamic reserve-aware rate limits, real forceReannounce(), UPLOAD_MODE seeding, and persistent
 * seeding state JSON restoration matching Windows restore_persisted_seeding.
 */
object AndroidTorrentEngine {
    private val session = SessionManager()
    private val handles = ConcurrentHashMap<String, TorrentHandle>()
    private val infoHashToId = ConcurrentHashMap<String, String>()
    private val pendingOnlyFiles = ConcurrentHashMap<String, Set<Int>>()
    private val observedPeakDlBps = AtomicLong(0L)
    private val executor: ScheduledExecutorService = Executors.newSingleThreadScheduledExecutor()
    @Volatile private var started = false
    @Volatile private var seedingFile: File? = null
    private val seedingFileLock = Any()
    @Volatile private var activeAutoHeadroom = false
    @Volatile private var activeDlCapBps = 0
    @Volatile private var activeUlCapBps = 0
    @Volatile private var activeReserveMbps = 0.0
    @Volatile private var lastAppliedDlBps = -1
    @Volatile private var lastAppliedUlBps = -1
    @Volatile private var cachedActiveCount = 0
    @Volatile private var onActiveWorkListener: (() -> Unit)? = null
    private val statsTickCount = AtomicLong(0L)

    fun setOnActiveWorkListener(listener: (() -> Unit)?) {
        onActiveWorkListener = listener
    }

    fun activeCount(): Int = cachedActiveCount

    fun updateDataDir(newDataDir: File) {
        synchronized(seedingFileLock) {
            seedingFile = File(newDataDir, "rutracker_seeding_state.json")
        }
    }

    fun ensureStarted(dataDir: File) {
        if (started) return
        synchronized(this) {
            if (started) return
            seedingFile = File(dataDir, "rutracker_seeding_state.json")
            val sp = SettingsPack().apply {
                setString(settings_pack.string_types.user_agent.swigValue(), "qBittorrent/5.0.0")
                setString(settings_pack.string_types.peer_fingerprint.swigValue(), "-qB5000-")
                setBoolean(settings_pack.bool_types.enable_dht.swigValue(), true)
                setBoolean(settings_pack.bool_types.enable_lsd.swigValue(), true)
                setBoolean(settings_pack.bool_types.enable_upnp.swigValue(), true)
                setBoolean(settings_pack.bool_types.enable_natpmp.swigValue(), true)
                setInteger(settings_pack.int_types.in_enc_policy.swigValue(), settings_pack.enc_policy.pe_enabled.swigValue())
                setInteger(settings_pack.int_types.out_enc_policy.swigValue(), settings_pack.enc_policy.pe_enabled.swigValue())
            }
            session.addListener(object : AlertListener {
                override fun types(): IntArray = intArrayOf(
                    AlertType.ADD_TORRENT.swig(),
                    AlertType.METADATA_RECEIVED.swig(),
                    AlertType.TORRENT_FINISHED.swig(),
                )

                override fun alert(alert: Alert<*>?) {
                    if (alert == null) return
                    if (alert.type() == AlertType.METADATA_RECEIVED) {
                        val meta = alert as? MetadataReceivedAlert ?: return
                        val th = meta.handle() ?: return
                        if (!th.isValid) return
                        val ih = runCatching { th.infoHash().toHex().lowercase() }.getOrNull() ?: return
                        val wanted = pendingOnlyFiles[ih] ?: return
                        executor.execute {
                            runCatching {
                                val handle = runCatching { session.find(Sha1Hash.parseHex(ih)) }.getOrNull() ?: th
                                if (applyOnlyFiles(handle, wanted)) {
                                    pendingOnlyFiles.remove(ih, wanted)
                                }
                            }
                        }
                    }
                }
            })
            runCatching { session.start(SessionParams(sp)) }
            started = true
            executor.execute {
                applyCurrentLimits()
                restorePersistedSeeding()
            }
            executor.scheduleAtFixedRate({ pushStats() }, 1500, 1500, TimeUnit.MILLISECONDS)
        }
    }

    fun addMagnet(
        id: String,
        magnet: String,
        saveDir: String,
        autoSeed: Boolean,
        dataDir: File,
        onlyFiles: IntArray? = null,
        torrentPath: String = "",
        startPaused: Boolean = false,
        title: String = "",
    ) {
        ensureStarted(dataDir)
        executor.execute {
            runCatching {
                val outDir = File(saveDir).apply { mkdirs() }
                val hashMatch = Regex("btih:([0-9a-fA-F]{40})").find(magnet)?.groupValues?.get(1)?.lowercase()
                val baseFlags = if (startPaused) {
                    TorrentFlags.PAUSED
                } else {
                    TorrentFlags.AUTO_MANAGED
                }
                val tf = File(torrentPath)
                if (torrentPath.isNotBlank() && tf.isFile) {
                    val ti = TorrentInfo(tf)
                    val prio = if (onlyFiles != null && onlyFiles.isNotEmpty()) {
                        val set = onlyFiles.toSet()
                        Array(ti.numFiles()) { idx ->
                            if (set.contains(idx)) Priority.DEFAULT else Priority.IGNORE
                        }
                    } else null
                    session.download(ti, outDir, null, prio, null, baseFlags)
                    val ih = ti.infoHash().toHex().lowercase()
                    infoHashToId[ih] = id
                    session.find(ti.infoHash())?.let { th ->
                        handles[id] = th
                        if (startPaused) th.pause()
                    }
                    if (autoSeed) {
                        persistSeeding(ih, saveDir, torrentPath, magnet, title, startPaused)
                    }
                } else {
                    if (hashMatch != null && onlyFiles != null && onlyFiles.isNotEmpty()) {
                        pendingOnlyFiles[hashMatch] = onlyFiles.toSet()
                    }
                    session.download(magnet, outDir, baseFlags)
                    if (hashMatch != null) {
                        infoHashToId[hashMatch] = id
                        session.find(Sha1Hash.parseHex(hashMatch))?.let { th ->
                            handles[id] = th
                            if (startPaused) th.pause()
                            pendingOnlyFiles[hashMatch]?.let { wanted ->
                                if (applyOnlyFiles(th, wanted)) {
                                    pendingOnlyFiles.remove(hashMatch, wanted)
                                }
                            }
                        }
                        if (autoSeed) {
                            persistSeeding(hashMatch, saveDir, "", magnet, title, startPaused)
                        }
                    }
                }
                if (!startPaused) {
                    if (cachedActiveCount == 0) cachedActiveCount = 1
                    onActiveWorkListener?.invoke()
                }
            }
        }
    }

    fun action(cmd: String, id: String) {
        executor.execute {
            runCatching {
                when (cmd) {
                    "pause_all" -> handles.values.forEach { if (it.isValid) it.pause() }
                    "resume_all" -> {
                        handles.values.forEach { if (it.isValid) it.resume() }
                        if (handles.isNotEmpty()) {
                            if (cachedActiveCount == 0) cachedActiveCount = handles.size
                            onActiveWorkListener?.invoke()
                        }
                    }
                    else -> {
                        val th = handles[id] ?: return@execute
                        when (cmd) {
                            "pause" -> th.pause()
                            "resume" -> {
                                th.resume()
                                if (cachedActiveCount == 0) cachedActiveCount = 1
                                onActiveWorkListener?.invoke()
                            }
                            "reannounce" -> {
                                th.forceReannounce()
                                th.forceDHTAnnounce()
                            }
                            "remove" -> {
                                val ih = runCatching { th.infoHash().toHex().lowercase() }.getOrNull()
                                session.remove(th)
                                handles.remove(id)
                                if (ih != null) {
                                    pendingOnlyFiles.remove(ih)
                                    infoHashToId.remove(ih)
                                    removePersistedSeeding(ih)
                                }
                                infoHashToId.entries.removeAll { it.value == id }
                            }
                        }
                    }
                }
            }
        }
    }

    fun setLimits(dlBps: Int, ulBps: Int) {
        val cleanDl = dlBps.coerceAtLeast(0)
        val cleanUl = ulBps.coerceAtLeast(0)
        activeAutoHeadroom = false
        activeDlCapBps = cleanDl
        activeUlCapBps = cleanUl
        activeReserveMbps = 0.0
        if (!started) return
        executor.execute { applySessionLimits(cleanDl, cleanUl) }
    }

    fun setLimitsWithReserve(dlBps: Int, ulBps: Int, reserveMbps: Double) {
        val cleanUl = ulBps.coerceAtLeast(0)
        val cleanReserve = reserveMbps.coerceAtLeast(0.0)
        activeAutoHeadroom = dlBps < 0 || cleanReserve > 0.0
        activeDlCapBps = dlBps
        activeUlCapBps = cleanUl
        activeReserveMbps = cleanReserve
        if (!started) return
        executor.execute { applyCurrentLimits() }
    }

    internal fun computeEffectiveDlLimit(dlBps: Int, reserveMbps: Double, peakBps: Long): Int {
        val reserveBps = (reserveMbps.coerceAtLeast(0.0) * 125_000.0).toLong()
        return when {
            dlBps < 0 -> {
                if (peakBps <= 0L) 0
                else (peakBps - reserveBps).coerceIn(0L, Int.MAX_VALUE.toLong()).toInt()
            }
            dlBps == 0 -> 0
            reserveBps > 0L && peakBps > 0L -> {
                minOf(dlBps.toLong(), peakBps - reserveBps).coerceIn(0L, Int.MAX_VALUE.toLong()).toInt()
            }
            else -> dlBps
        }
    }

    fun stop() {
        runCatching {
            if (started) session.stop()
            executor.shutdownNow()
        }
    }

    private fun applyCurrentLimits() {
        val effDl = if (activeAutoHeadroom) {
            computeEffectiveDlLimit(activeDlCapBps, activeReserveMbps, observedPeakDlBps.get())
        } else {
            activeDlCapBps.coerceAtLeast(0)
        }
        applySessionLimits(effDl, activeUlCapBps.coerceAtLeast(0))
    }

    private fun applySessionLimits(dlBps: Int, ulBps: Int) {
        if (dlBps == lastAppliedDlBps && ulBps == lastAppliedUlBps) return
        runCatching {
            val sp = SettingsPack().apply {
                setInteger(settings_pack.int_types.download_rate_limit.swigValue(), dlBps.coerceAtLeast(0))
                setInteger(settings_pack.int_types.upload_rate_limit.swigValue(), ulBps.coerceAtLeast(0))
            }
            session.applySettings(sp)
            lastAppliedDlBps = dlBps.coerceAtLeast(0)
            lastAppliedUlBps = ulBps.coerceAtLeast(0)
        }
    }

    private fun applyOnlyFiles(th: TorrentHandle, wanted: Set<Int>): Boolean {
        if (!th.isValid || wanted.isEmpty()) return false
        val ti = th.torrentFile() ?: return false
        val numFiles = ti.numFiles()
        if (numFiles <= 0) return false
        val prios = Array(numFiles) { idx ->
            if (wanted.contains(idx)) Priority.DEFAULT else Priority.IGNORE
        }
        th.prioritizeFiles(prios)
        return true
    }

    private fun recordObservedPeak(sampleBps: Long): Boolean {
        if (sampleBps <= 0L) return false
        while (true) {
            val prev = observedPeakDlBps.get()
            if (sampleBps <= prev) return false
            if (observedPeakDlBps.compareAndSet(prev, sampleBps)) return true
        }
    }

    private fun restorePersistedSeeding() {
        val arr = synchronized(seedingFileLock) {
            val f = seedingFile ?: return
            if (!f.isFile) return
            readSeedingArrayLocked(f)
        }
        if (arr.length() == 0) return

        val restoredArr = JSONArray()
        var activeRestored = 0

        for (i in 0 until arr.length()) {
            val obj = arr.optJSONObject(i) ?: continue
            runCatching {
                val infoHash = obj.optString("InfoHash", obj.optString("infoHash", "")).trim().lowercase()
                val contentDir = obj.optString("ContentDir", obj.optString("contentDir", "")).trim()
                val torrentPath = obj.optString("TorrentFilePath", obj.optString("torrentFilePath", "")).trim()
                val magnetLink = obj.optString("MagnetLink", obj.optString("magnetLink", "")).trim()
                val displayTitle = obj.optString("DisplayTitle", obj.optString("displayTitle", "")).trim()
                val totalSize = obj.optLong("TotalSizeBytes", obj.optLong("totalSizeBytes", 0L)).coerceAtLeast(0L)
                val totalUploaded = obj.optLong("TotalUploadedBytes", obj.optLong("totalUploadedBytes", 0L)).coerceAtLeast(0L)
                val isPaused = obj.optBoolean("IsPaused", obj.optBoolean("isPaused", false))

                if (infoHash.isEmpty() || contentDir.isEmpty()) return@runCatching
                val outDir = File(contentDir)
                if (!outDir.isDirectory) return@runCatching
                if (infoHashToId.containsKey(infoHash)) return@runCatching

                val flags = if (isPaused) {
                    TorrentFlags.UPLOAD_MODE.or_(TorrentFlags.PAUSED)
                } else {
                    TorrentFlags.UPLOAD_MODE.or_(TorrentFlags.AUTO_MANAGED)
                }
                val tf = File(torrentPath)
                var effectiveHash = infoHash
                var effectiveId = "seed_${infoHash.take(12)}"
                if (torrentPath.isNotBlank() && tf.isFile) {
                    val ti = TorrentInfo(tf)
                    val ih = ti.infoHash().toHex().lowercase()
                    val id = "seed_${ih.take(12)}"
                    if (infoHashToId.containsKey(ih)) return@runCatching
                    session.download(ti, outDir, null, null, null, flags)
                    infoHashToId[ih] = id
                    session.find(ti.infoHash())?.let { th ->
                        handles[id] = th
                        if (isPaused) th.pause()
                    }
                    effectiveHash = ih
                    effectiveId = id
                } else {
                    val mag = if (magnetLink.isNotBlank()) magnetLink else "magnet:?xt=urn:btih:$infoHash"
                    session.download(mag, outDir, flags)
                    infoHashToId[infoHash] = effectiveId
                    if (infoHash.length == 40) {
                        runCatching { session.find(Sha1Hash.parseHex(infoHash)) }.getOrNull()?.let { th ->
                            handles[effectiveId] = th
                            if (isPaused) th.pause()
                        }
                    }
                }
                if (!isPaused) activeRestored++
                val title = displayTitle.ifBlank { outDir.name.ifBlank { effectiveHash.take(12) } }
                restoredArr.put(JSONObject().apply {
                    put("id", effectiveId)
                    put("infoHash", effectiveHash)
                    put("title", title)
                    put("saveDir", contentDir)
                    put("total", totalSize)
                    put("downloaded", totalSize)
                    put("uploaded", totalUploaded)
                    put("progress", 100.0)
                    put("paused", isPaused)
                    put("seeding", !isPaused)
                    put("stage", if (isPaused) "paused" else "seeding")
                })
            }
        }
        cachedActiveCount = activeRestored
        if (restoredArr.length() > 0) {
            runCatching { RustCore.syncRestoredSeeds(restoredArr.toString()) }
        }
        if (activeRestored > 0) {
            onActiveWorkListener?.invoke()
        }
    }

    private fun pushStats() {
        if (handles.isEmpty() && infoHashToId.isEmpty()) {
            cachedActiveCount = 0
            return
        }
        runCatching {
            infoHashToId.forEach { (hash, id) ->
                if (!handles.containsKey(id) && hash.length == 40) {
                    runCatching { session.find(Sha1Hash.parseHex(hash)) }.getOrNull()?.let { handles[id] = it }
                }
            }
            val arr = JSONArray()
            var totalDownBps = 0L
            var activeNow = 0
            handles.forEach { (id, th) ->
                if (!th.isValid) return@forEach
                if (pendingOnlyFiles.isNotEmpty()) {
                    val ih = runCatching { th.infoHash().toHex().lowercase() }.getOrNull()
                    if (ih != null) {
                        val wanted = pendingOnlyFiles[ih]
                        if (wanted != null && applyOnlyFiles(th, wanted)) {
                            pendingOnlyFiles.remove(ih, wanted)
                        }
                    }
                }
                val st = th.status()
                val dlRate = st.downloadPayloadRate().toLong().coerceAtLeast(0)
                totalDownBps += dlRate
                val isPaused = st.flags().and_(TorrentFlags.PAUSED).non_zero()
                if (!isPaused) activeNow++
                val stage = when {
                    isPaused -> "paused"
                    st.isFinished || st.isSeeding -> "seeding"
                    st.totalWanted() <= 0 -> "metadata"
                    else -> "downloading"
                }
                arr.put(JSONObject().apply {
                    put("id", id)
                    put("progress", (st.progress() * 100f).toDouble())
                    put("downloaded", st.totalWantedDone())
                    put("total", st.totalWanted())
                    put("uploaded", st.totalPayloadUpload())
                    put("downBps", dlRate)
                    put("upBps", st.uploadPayloadRate().toLong().coerceAtLeast(0))
                    put("peers", st.numPeers())
                    put("stage", stage)
                })
            }
            cachedActiveCount = activeNow
            val peakIncreased = recordObservedPeak(totalDownBps)
            if (activeAutoHeadroom && peakIncreased) {
                applyCurrentLimits()
            }
            if (arr.length() > 0) {
                RustCore.onAndroidTorrentUpdate(arr.toString())
            }
            if (statsTickCount.incrementAndGet() % 20L == 0L) {
                flushUploadedBytesToSeedingState()
            }
        }
    }

    private fun flushUploadedBytesToSeedingState() {
        if (handles.isEmpty()) return
        val byHash = HashMap<String, Pair<Long, Boolean>>()
        handles.values.forEach { th ->
            if (!th.isValid) return@forEach
            val ih = runCatching { th.infoHash().toHex().lowercase() }.getOrNull() ?: return@forEach
            val st = th.status()
            val up = st.totalPayloadUpload().coerceAtLeast(0L)
            val paused = st.flags().and_(TorrentFlags.PAUSED).non_zero()
            byHash[ih] = Pair(up, paused)
        }
        if (byHash.isEmpty()) return
        synchronized(seedingFileLock) {
            val f = seedingFile ?: return
            if (!f.isFile) return
            runCatching {
                val arr = readSeedingArrayLocked(f)
                if (arr.length() == 0) return
                var dirty = false
                for (i in 0 until arr.length()) {
                    val obj = arr.optJSONObject(i) ?: continue
                    val ih = obj.optString("InfoHash", obj.optString("infoHash", "")).trim().lowercase()
                    val stats = byHash[ih] ?: continue
                    val prevUp = obj.optLong("TotalUploadedBytes", 0L)
                    if (stats.first > prevUp) {
                        obj.put("TotalUploadedBytes", stats.first)
                        dirty = true
                    }
                    if (obj.optBoolean("IsPaused", false) != stats.second) {
                        obj.put("IsPaused", stats.second)
                        dirty = true
                    }
                }
                if (dirty) {
                    writeSeedingArrayLocked(f, arr)
                }
            }
        }
    }

    private fun readSeedingArrayLocked(f: File): JSONArray {
        if (!f.isFile) return JSONArray()
        return runCatching {
            val raw = f.readText(Charsets.UTF_8).trimStart('\uFEFF').trim()
            if (raw.isEmpty()) JSONArray() else JSONArray(raw)
        }.getOrElse { JSONArray() }
    }

    private fun writeSeedingArrayLocked(f: File, arr: JSONArray) {
        f.parentFile?.mkdirs()
        val tmp = File(f.parentFile, "${f.name}.${System.nanoTime()}.tmp")
        val bytes = arr.toString(2).toByteArray(Charsets.UTF_8)
        runCatching {
            FileOutputStream(tmp).use { fos ->
                fos.write(bytes)
                fos.flush()
                runCatching { fos.fd.sync() }
            }
            if (!tmp.renameTo(f)) {
                if (f.exists()) f.delete()
                if (!tmp.renameTo(f)) {
                    FileOutputStream(f).use { fos ->
                        fos.write(bytes)
                        fos.flush()
                        runCatching { fos.fd.sync() }
                    }
                    tmp.delete()
                }
            }
        }.onFailure {
            runCatching { tmp.delete() }
            runCatching {
                FileOutputStream(f).use { fos ->
                    fos.write(bytes)
                    fos.flush()
                    runCatching { fos.fd.sync() }
                }
            }
        }
    }

    private fun persistSeeding(
        infoHash: String,
        saveDir: String,
        torrentPath: String = "",
        magnetLink: String = "",
        displayTitle: String = "",
        isPaused: Boolean = false,
    ) {
        synchronized(seedingFileLock) {
            val f = seedingFile ?: return
            runCatching {
                val arr = readSeedingArrayLocked(f)
                for (i in 0 until arr.length()) {
                    val existing = arr.optJSONObject(i) ?: continue
                    if (existing.optString("InfoHash").equals(infoHash, ignoreCase = true)) {
                        existing.put("ContentDir", saveDir)
                        if (torrentPath.isNotBlank()) existing.put("TorrentFilePath", torrentPath)
                        if (magnetLink.isNotBlank()) existing.put("MagnetLink", magnetLink)
                        if (displayTitle.isNotBlank()) existing.put("DisplayTitle", displayTitle)
                        existing.put("IsPaused", isPaused)
                        writeSeedingArrayLocked(f, arr)
                        return
                    }
                }
                arr.put(JSONObject().apply {
                    put("InfoHash", infoHash)
                    put("DisplayTitle", displayTitle)
                    put("ContentDir", saveDir)
                    put("TorrentFilePath", torrentPath)
                    put("MagnetLink", magnetLink)
                    put("IsPaused", isPaused)
                })
                writeSeedingArrayLocked(f, arr)
            }
        }
    }

    private fun removePersistedSeeding(infoHash: String) {
        synchronized(seedingFileLock) {
            val f = seedingFile ?: return
            if (!f.isFile) return
            runCatching {
                val arr = readSeedingArrayLocked(f)
                val kept = JSONArray()
                var removed = false
                for (i in 0 until arr.length()) {
                    val item = arr.optJSONObject(i) ?: continue
                    if (item.optString("InfoHash").equals(infoHash, ignoreCase = true)) {
                        removed = true
                    } else {
                        kept.put(item)
                    }
                }
                if (removed) {
                    writeSeedingArrayLocked(f, kept)
                }
            }
        }
    }
}
