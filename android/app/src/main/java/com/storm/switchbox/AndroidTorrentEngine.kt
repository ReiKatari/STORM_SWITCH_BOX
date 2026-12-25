package com.storm.switchbox

import org.json.JSONArray
import org.json.JSONObject
import org.libtorrent4j.AlertListener
import org.libtorrent4j.SessionManager
import org.libtorrent4j.SessionParams
import org.libtorrent4j.SettingsPack
import org.libtorrent4j.TorrentHandle
import org.libtorrent4j.alerts.Alert
import org.libtorrent4j.alerts.AlertType
import org.libtorrent4j.swig.settings_pack
import java.io.File
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit

/**
 * Android BitTorrent engine backed by libtorrent4j 2.1.0-31 (matching 9.0.1 RuTrackerCloudEngine).
 * Supports MSE/PE RC4 encryption, DHT/LSD/UPnP/NAT-PMP, selective files, rate limits,
 * real forceReannounce(), UPLOAD_MODE seeding, and persistent seeding state JSON.
 */
object AndroidTorrentEngine {
    private val session = SessionManager()
    private val handles = ConcurrentHashMap<String, TorrentHandle>()
    private val infoHashToId = ConcurrentHashMap<String, String>()
    private val executor: ScheduledExecutorService = Executors.newSingleThreadScheduledExecutor()
    @Volatile private var started = false
    @Volatile private var seedingFile: File? = null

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
                override fun types(): IntArray? = intArrayOf(AlertType.ADD_TORRENT.swig(), AlertType.TORRENT_FINISHED.swig())
                override fun alert(alert: Alert<*>?) {
                    // periodic poller reports full stats
                }
            })
            runCatching { session.start(SessionParams(sp)) }
            started = true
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
    ) {
        ensureStarted(dataDir)
        executor.execute {
            runCatching {
                val outDir = File(saveDir).apply { mkdirs() }
                val hashMatch = Regex("btih:([0-9a-fA-F]{40})").find(magnet)?.groupValues?.get(1)?.lowercase()
                val baseFlags = if (startPaused) {
                    org.libtorrent4j.TorrentFlags.PAUSED
                } else {
                    org.libtorrent4j.TorrentFlags.AUTO_MANAGED
                }
                val tf = File(torrentPath)
                if (torrentPath.isNotBlank() && tf.isFile) {
                    val ti = org.libtorrent4j.TorrentInfo(tf)
                    val prio = if (onlyFiles != null && onlyFiles.isNotEmpty()) {
                        val set = onlyFiles.toSet()
                        Array(ti.numFiles()) { idx ->
                            if (set.contains(idx)) org.libtorrent4j.Priority.DEFAULT else org.libtorrent4j.Priority.IGNORE
                        }
                    } else null
                    session.download(ti, outDir, null, prio, null, baseFlags)
                    val ih = ti.infoHash().toHex().lowercase()
                    infoHashToId[ih] = id
                    session.find(ti.infoHash())?.let { th ->
                        handles[id] = th
                        if (startPaused) th.pause()
                        if (autoSeed) persistSeeding(ih, saveDir)
                    }
                } else {
                    session.download(magnet, outDir, baseFlags)
                    if (hashMatch != null) {
                        infoHashToId[hashMatch] = id
                        session.find(org.libtorrent4j.Sha1Hash.parseHex(hashMatch))?.let { th ->
                            handles[id] = th
                            if (startPaused) th.pause()
                            if (onlyFiles != null && onlyFiles.isNotEmpty()) {
                                val ti = th.torrentFile()
                                if (ti != null) {
                                    val set = onlyFiles.toSet()
                                    val prios = Array(ti.numFiles()) { idx ->
                                        if (set.contains(idx)) org.libtorrent4j.Priority.DEFAULT else org.libtorrent4j.Priority.IGNORE
                                    }
                                    th.prioritizeFiles(prios)
                                }
                            }
                            if (autoSeed) persistSeeding(hashMatch, saveDir)
                        }
                    }
                }
            }
        }
    }

    fun action(cmd: String, id: String) {
        executor.execute {
            runCatching {
                when (cmd) {
                    "pause_all" -> handles.values.forEach { if (it.isValid) it.pause() }
                    "resume_all" -> handles.values.forEach { if (it.isValid) it.resume() }
                    else -> {
                        val th = handles[id] ?: return@execute
                        when (cmd) {
                            "pause" -> th.pause()
                            "resume" -> th.resume()
                            "reannounce" -> {
                                th.forceReannounce()
                                th.forceDHTAnnounce()
                            }
                            "remove" -> {
                                session.remove(th)
                                handles.remove(id)
                            }
                        }
                    }
                }
            }
        }
    }

    fun setLimits(dlBps: Int, ulBps: Int) {
        if (!started) return
        executor.execute {
            runCatching {
                val sp = SettingsPack().apply {
                    setInteger(settings_pack.int_types.download_rate_limit.swigValue(), dlBps.coerceAtLeast(0))
                    setInteger(settings_pack.int_types.upload_rate_limit.swigValue(), ulBps.coerceAtLeast(0))
                }
                session.applySettings(sp)
            }
        }
    }

    fun stop() {
        runCatching {
            if (started) session.stop()
            executor.shutdownNow()
        }
    }

    private fun pushStats() {
        if (handles.isEmpty() && infoHashToId.isEmpty()) return
        runCatching {
            infoHashToId.forEach { (hash, id) ->
                if (!handles.containsKey(id)) {
                    session.find(org.libtorrent4j.Sha1Hash.parseHex(hash))?.let { handles[id] = it }
                }
            }
            val arr = JSONArray()
            handles.forEach { (id, th) ->
                if (!th.isValid) return@forEach
                val st = th.status()
                val isPaused = st.flags().and_(org.libtorrent4j.TorrentFlags.PAUSED).non_zero()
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
                    put("downBps", st.downloadPayloadRate().toLong().coerceAtLeast(0))
                    put("upBps", st.uploadPayloadRate().toLong().coerceAtLeast(0))
                    put("peers", st.numPeers())
                    put("stage", stage)
                })
            }
            if (arr.length() > 0) {
                RustCore.onAndroidTorrentUpdate(arr.toString())
            }
        }
    }

    private fun persistSeeding(infoHash: String, saveDir: String) {
        val f = seedingFile ?: return
        runCatching {
            val arr = if (f.exists()) JSONArray(f.readText()) else JSONArray()
            for (i in 0 until arr.length()) {
                if (arr.optJSONObject(i)?.optString("InfoHash").equals(infoHash, true)) return
            }
            arr.put(JSONObject().apply {
                put("InfoHash", infoHash)
                put("ContentDir", saveDir)
                put("IsPaused", false)
            })
            f.writeText(arr.toString(2))
        }
    }
}
