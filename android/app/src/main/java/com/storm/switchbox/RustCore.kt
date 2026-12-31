package com.storm.switchbox

object RustCore {
    init {
        System.loadLibrary("storm_switch_core")
    }

    external fun startServer(dataDir: String, osLang: String): String
    external fun isServerRunning(): Boolean
    external fun setLowRamMode(lowRam: Boolean)
    external fun trimMemoryCaches()
    external fun setSecretsDir(secretsDir: String)
    external fun updateDataDir(newDir: String)
    external fun onFilesPicked(pathsJson: String, mode: String)
    external fun onFolderPicked(path: String, target: String)
    external fun onTurnstileCookies(cfCookie: String, userAgent: String)
    external fun getActiveTaskCount(): Int
    external fun getActiveTaskLabel(): String
    external fun startAllTasks()
    external fun pauseAllTasks()
    external fun cancelAllTasks()
    external fun stopServers()
    external fun onAndroidTorrentUpdate(updatesJson: String)
    external fun syncRestoredSeeds(seedsJson: String)
}
