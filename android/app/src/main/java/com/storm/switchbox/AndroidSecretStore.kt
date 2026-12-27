package com.storm.switchbox

import android.content.Context
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import androidx.annotation.RequiresApi
import java.io.File
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.IvParameterSpec
import javax.crypto.spec.SecretKeySpec

/**
 * App-private encrypted secret storage for RuTracker cookies and credentials.
 * Uses Android Keystore AES/GCM/NoPadding on API 23+ ("aks:...") and falls back
 * cleanly to an app-private AES key stored in MODE_PRIVATE SharedPreferences on
 * legacy API 21-22 ("lks:" / "lkc:"). Never writes secrets to external storage.
 */
object AndroidSecretStore {
    private const val TAG = "AndroidSecretStore"
    private const val ANDROID_KEYSTORE = "AndroidKeyStore"
    private const val KEY_ALIAS = "storm_switchbox_secret_v1"
    private const val PREFS_NAME = "storm_secret_store"
    private const val PREF_LEGACY_KEY = "legacy_aes_key_b64"
    private const val PREFIX_AKS = "aks:"
    private const val PREFIX_LKS = "lks:"
    private const val PREFIX_LKC = "lkc:"
    private const val PREFIX_DPAPI = "dpapi:"
    private const val GCM_IV_LEN = 12
    private const val GCM_TAG_BITS = 128
    private const val CBC_IV_LEN = 16

    @Volatile
    private var appContext: Context? = null
    private val keyLock = Any()
    private val rng = SecureRandom()

    @JvmStatic
    fun init(context: Context) {
        val app = context.applicationContext ?: context
        appContext = app
        runCatching {
            File(app.filesDir, "secrets").mkdirs()
        }
    }

    @JvmStatic
    fun getSecretsDir(): String {
        val ctx = appContext ?: return ""
        val dir = File(ctx.filesDir, "secrets")
        dir.mkdirs()
        return dir.absolutePath
    }

    @JvmStatic
    fun protectSecret(plain: String): String {
        if (plain.isEmpty()) return ""
        if (plain.startsWith(PREFIX_AKS) || plain.startsWith(PREFIX_LKS) || plain.startsWith(PREFIX_LKC)) {
            return plain
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            return runCatching { encryptWithKeystore(plain) }
                .onFailure { err ->
                    Log.e(TAG, "AndroidKeyStore encryption failed (fail-closed)", err)
                }
                .getOrDefault("")
        }
        return runCatching { encryptWithLegacyKey(plain) }
            .onFailure { err ->
                Log.e(TAG, "Legacy secret encryption failed (fail-closed)", err)
            }
            .getOrDefault("")
    }

    @JvmStatic
    fun unprotectSecret(stored: String): String {
        if (stored.isEmpty()) return ""
        return when {
            stored.startsWith(PREFIX_AKS) -> {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                    runCatching { decryptWithKeystore(stored.removePrefix(PREFIX_AKS)) }.getOrDefault("")
                } else {
                    ""
                }
            }
            stored.startsWith(PREFIX_LKS) -> {
                runCatching { decryptWithLegacyGcm(stored.removePrefix(PREFIX_LKS)) }.getOrDefault("")
            }
            stored.startsWith(PREFIX_LKC) -> {
                runCatching { decryptWithLegacyCbc(stored.removePrefix(PREFIX_LKC)) }.getOrDefault("")
            }
            stored.startsWith(PREFIX_DPAPI) -> ""
            // Backward-compatible with legacy plaintext so existing users migrate on next save
            else -> stored
        }
    }

    @JvmStatic
    fun saveSecretFile(keyName: String, plain: String): Boolean {
        val dirPath = getSecretsDir()
        if (dirPath.isEmpty()) return false
        val safeName = keyName.replace(Regex("[^a-zA-Z0-9._-]"), "_")
        if (safeName.isEmpty()) return false
        val target = File(dirPath, "$safeName.sec")
        return runCatching {
            if (plain.isEmpty()) {
                if (target.exists()) target.delete()
                true
            } else {
                val protectedValue = protectSecret(plain)
                if (protectedValue.isEmpty()) {
                    false
                } else {
                    target.writeText(protectedValue, Charsets.UTF_8)
                    true
                }
            }
        }.getOrDefault(false)
    }

    @JvmStatic
    fun readSecretFile(keyName: String): String {
        val dirPath = getSecretsDir()
        if (dirPath.isEmpty()) return ""
        val safeName = keyName.replace(Regex("[^a-zA-Z0-9._-]"), "_")
        if (safeName.isEmpty()) return ""
        val target = File(dirPath, "$safeName.sec")
        if (!target.isFile) return ""
        return runCatching {
            unprotectSecret(target.readText(Charsets.UTF_8).trim())
        }.getOrDefault("")
    }

    @RequiresApi(Build.VERSION_CODES.M)
    private fun getOrCreateKeystoreKey(): SecretKey {
        synchronized(keyLock) {
            val ks = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
            val existing = (ks.getEntry(KEY_ALIAS, null) as? KeyStore.SecretKeyEntry)?.secretKey
            if (existing != null) return existing

            val kg = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE)
            val spec = KeyGenParameterSpec.Builder(
                KEY_ALIAS,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .setRandomizedEncryptionRequired(true)
                .build()
            kg.init(spec)
            return kg.generateKey()
        }
    }

    @RequiresApi(Build.VERSION_CODES.M)
    private fun encryptWithKeystore(plain: String): String {
        val key = getOrCreateKeystoreKey()
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key)
        val iv = cipher.iv
        val ct = cipher.doFinal(plain.toByteArray(Charsets.UTF_8))
        val combined = ByteArray(iv.size + ct.size)
        System.arraycopy(iv, 0, combined, 0, iv.size)
        System.arraycopy(ct, 0, combined, iv.size, ct.size)
        return PREFIX_AKS + Base64.encodeToString(combined, Base64.NO_WRAP)
    }

    @RequiresApi(Build.VERSION_CODES.M)
    private fun decryptWithKeystore(b64: String): String {
        val raw = Base64.decode(b64, Base64.DEFAULT)
        if (raw.size <= GCM_IV_LEN) return ""
        val iv = raw.copyOfRange(0, GCM_IV_LEN)
        val ct = raw.copyOfRange(GCM_IV_LEN, raw.size)
        val key = getOrCreateKeystoreKey()
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(GCM_TAG_BITS, iv))
        return String(cipher.doFinal(ct), Charsets.UTF_8)
    }

    private fun getOrCreateLegacyKey(): SecretKey {
        val ctx = appContext ?: throw IllegalStateException("AndroidSecretStore not initialized")
        synchronized(keyLock) {
            val prefs = ctx.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            val keyFile = File(File(ctx.filesDir, "secrets"), "legacy_master.key")
            val existingB64 = prefs.getString(PREF_LEGACY_KEY, null)
            if (!existingB64.isNullOrBlank()) {
                val decoded = runCatching { Base64.decode(existingB64, Base64.NO_WRAP) }.getOrNull()
                if (decoded != null && decoded.size == 32) {
                    if (keyFile.exists()) runCatching { keyFile.delete() }
                    return SecretKeySpec(decoded, "AES")
                }
            }
            // One-time migration from legacy on-disk key file into MODE_PRIVATE SharedPreferences, then delete file
            if (keyFile.isFile) {
                val fileBytes = runCatching { Base64.decode(keyFile.readText(Charsets.UTF_8).trim(), Base64.NO_WRAP) }.getOrNull()
                if (fileBytes != null && fileBytes.size == 32) {
                    prefs.edit().putString(PREF_LEGACY_KEY, Base64.encodeToString(fileBytes, Base64.NO_WRAP)).commit()
                    runCatching { keyFile.delete() }
                    return SecretKeySpec(fileBytes, "AES")
                }
                runCatching { keyFile.delete() }
            }
            val rawKey = ByteArray(32)
            rng.nextBytes(rawKey)
            val b64 = Base64.encodeToString(rawKey, Base64.NO_WRAP)
            prefs.edit().putString(PREF_LEGACY_KEY, b64).commit()
            return SecretKeySpec(rawKey, "AES")
        }
    }

    private fun encryptWithLegacyKey(plain: String): String {
        val key = getOrCreateLegacyKey()
        val data = plain.toByteArray(Charsets.UTF_8)
        return runCatching {
            val iv = ByteArray(GCM_IV_LEN)
            rng.nextBytes(iv)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, key, GCMParameterSpec(GCM_TAG_BITS, iv))
            val ct = cipher.doFinal(data)
            val combined = ByteArray(iv.size + ct.size)
            System.arraycopy(iv, 0, combined, 0, iv.size)
            System.arraycopy(ct, 0, combined, iv.size, ct.size)
            PREFIX_LKS + Base64.encodeToString(combined, Base64.NO_WRAP)
        }.getOrElse {
            val iv = ByteArray(CBC_IV_LEN)
            rng.nextBytes(iv)
            val cipher = Cipher.getInstance("AES/CBC/PKCS5Padding")
            cipher.init(Cipher.ENCRYPT_MODE, key, IvParameterSpec(iv))
            val ct = cipher.doFinal(data)
            val combined = ByteArray(iv.size + ct.size)
            System.arraycopy(iv, 0, combined, 0, iv.size)
            System.arraycopy(ct, 0, combined, iv.size, ct.size)
            PREFIX_LKC + Base64.encodeToString(combined, Base64.NO_WRAP)
        }
    }

    private fun decryptWithLegacyGcm(b64: String): String {
        val raw = Base64.decode(b64, Base64.DEFAULT)
        if (raw.size <= GCM_IV_LEN) return ""
        val iv = raw.copyOfRange(0, GCM_IV_LEN)
        val ct = raw.copyOfRange(GCM_IV_LEN, raw.size)
        val key = getOrCreateLegacyKey()
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(GCM_TAG_BITS, iv))
        return String(cipher.doFinal(ct), Charsets.UTF_8)
    }

    private fun decryptWithLegacyCbc(b64: String): String {
        val raw = Base64.decode(b64, Base64.DEFAULT)
        if (raw.size <= CBC_IV_LEN) return ""
        val iv = raw.copyOfRange(0, CBC_IV_LEN)
        val ct = raw.copyOfRange(CBC_IV_LEN, raw.size)
        val key = getOrCreateLegacyKey()
        val cipher = Cipher.getInstance("AES/CBC/PKCS5Padding")
        cipher.init(Cipher.DECRYPT_MODE, key, IvParameterSpec(iv))
        return String(cipher.doFinal(ct), Charsets.UTF_8)
    }
}
