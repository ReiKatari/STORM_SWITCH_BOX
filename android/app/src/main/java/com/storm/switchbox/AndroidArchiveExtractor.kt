package com.storm.switchbox

import android.util.Log
import net.sf.sevenzipjbinding.ArchiveFormat
import net.sf.sevenzipjbinding.ExtractAskMode
import net.sf.sevenzipjbinding.ExtractOperationResult
import net.sf.sevenzipjbinding.IArchiveExtractCallback
import net.sf.sevenzipjbinding.IInArchive
import net.sf.sevenzipjbinding.ISequentialOutStream
import net.sf.sevenzipjbinding.PropID
import net.sf.sevenzipjbinding.SevenZip
import net.sf.sevenzipjbinding.impl.RandomAccessFileInStream
import org.json.JSONArray
import java.io.File
import java.io.FileOutputStream
import java.io.RandomAccessFile

/**
 * Android RAR4/RAR5/7z/XZ/BZ2/TAR extractor backed by 7-Zip-JBinding-4Android.
 * Enforces strict canonical-path zip-slip protection before writing any file.
 */
object AndroidArchiveExtractor {
    private const val TAG = "AndroidArchiveExtractor"

    fun extract(archivePath: String, destDirPath: String): Result<List<String>> {
        return try {
            val archiveFile = File(archivePath)
            if (!archiveFile.isFile) {
                throw java.io.FileNotFoundException("Archive not found: $archivePath")
            }
            val destDir = File(destDirPath).apply { mkdirs() }
            val destCanon = destDir.canonicalPath + File.separator
            val extracted = mutableListOf<String>()
            var lastError: String? = null

            RandomAccessFile(archiveFile, "r").use { raf ->
                val fmt: ArchiveFormat? = when (archiveFile.extension.lowercase()) {
                    "7z" -> ArchiveFormat.SEVEN_ZIP
                    "rar" -> ArchiveFormat.RAR5
                    "zip" -> ArchiveFormat.ZIP
                    "tar" -> ArchiveFormat.TAR
                    else -> null
                }
                val inArc: IInArchive = try {
                    SevenZip.openInArchive(fmt, RandomAccessFileInStream(raf))
                } catch (_: Exception) {
                    // Catch Exception only so UnsatisfiedLinkError / Error surfaces clearly
                    raf.seek(0)
                    SevenZip.openInArchive(null, RandomAccessFileInStream(raf))
                }
                inArc.use { arc ->
                    val count = arc.numberOfItems
                    val indices = IntArray(count) { it }
                    var curOut: FileOutputStream? = null
                    try {
                        arc.extract(indices, false, object : IArchiveExtractCallback {
                            private var curFile: File? = null

                            override fun setTotal(total: Long) {}
                            override fun setCompleted(complete: Long) {}

                            override fun getStream(index: Int, mode: ExtractAskMode): ISequentialOutStream? {
                                runCatching { curOut?.close() }
                                curOut = null
                                if (mode != ExtractAskMode.EXTRACT) return null
                                val rel = arc.getStringProperty(index, PropID.PATH) ?: return null
                                val isDir = (arc.getProperty(index, PropID.IS_FOLDER) as? Boolean) == true
                                val target = File(destDir, rel.replace('\\', File.separatorChar))
                                val targetCanon = target.canonicalPath
                                if (!targetCanon.startsWith(destCanon) && targetCanon != destDir.canonicalPath) {
                                    throw SecurityException("Blocked archive path traversal: $rel")
                                }
                                if (isDir) {
                                    target.mkdirs()
                                    return null
                                }
                                target.parentFile?.mkdirs()
                                curFile = target
                                val fos = FileOutputStream(target)
                                curOut = fos
                                return ISequentialOutStream { data ->
                                    fos.write(data)
                                    data.size
                                }
                            }

                            override fun prepareOperation(mode: ExtractAskMode) {}
                            override fun setOperationResult(result: ExtractOperationResult) {
                                runCatching {
                                    curOut?.flush()
                                    curOut?.close()
                                }
                                curOut = null
                                if (result == ExtractOperationResult.OK) {
                                    curFile?.let { extracted.add(it.absolutePath) }
                                } else {
                                    lastError = result.name
                                }
                                curFile = null
                            }
                        })
                    } finally {
                        runCatching { curOut?.close() }
                        curOut = null
                    }
                }
            }
            if (lastError != null) {
                throw IllegalStateException("Archive extraction failed: $lastError")
            }
            Result.success(extracted)
        } catch (e: Exception) {
            Result.failure(e)
        }
    }

    /**
     * JNI-friendly helper returning a JSON array of extracted absolute paths,
     * or "ERR:<message>" on failure.
     */
    fun extractToJson(archivePath: String, destDirPath: String): String {
        return try {
            val res = extract(archivePath, destDirPath)
            if (res.isSuccess) {
                val arr = JSONArray()
                res.getOrNull()?.forEach { arr.put(it) }
                arr.toString()
            } else {
                "ERR:" + (res.exceptionOrNull()?.message ?: "unknown archive extraction error")
            }
        } catch (err: UnsatisfiedLinkError) {
            Log.e(TAG, "Missing native 7-Zip ABI library", err)
            "ERR:Missing native 7-Zip library (${err.message ?: "UnsatisfiedLinkError"})"
        } catch (err: LinkageError) {
            Log.e(TAG, "Native 7-Zip linkage failure", err)
            "ERR:${err.javaClass.simpleName}: ${err.message ?: "linkage error"}"
        }
    }
}
