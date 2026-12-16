package com.tiya.music.downloads

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.Data
import androidx.work.ExistingWorkPolicy
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import com.tiya.music.data.db.DownloadDao
import com.tiya.music.data.db.DownloadEntity
import com.tiya.music.domain.DownloadRecord
import com.tiya.music.domain.DownloadStatus
import com.tiya.music.domain.Track
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import java.io.File
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class DownloadRepository @Inject constructor(
    @ApplicationContext private val context: Context,
    private val downloadDao: DownloadDao,
) {
    val downloads: Flow<List<DownloadRecord>> = downloadDao.observeDownloads().map { list ->
        list.map {
            DownloadRecord(
                trackId = it.trackId,
                title = it.title,
                artist = it.artist,
                localPath = it.localPath,
                format = it.format,
                sizeBytes = it.sizeBytes,
                status = runCatching { DownloadStatus.valueOf(it.status) }.getOrDefault(DownloadStatus.FAILED),
                progress = it.progress,
                createdAtMs = it.createdAtMs,
            )
        }
    }

    suspend fun enqueueDownload(track: Track, format: String) {
        val destFile = File(downloadsDir(), "${track.id.replace(':', '_')}.${format.lowercase()}")
        downloadDao.upsert(
            DownloadEntity(
                trackId = track.id,
                title = track.title,
                artist = track.artist,
                localPath = destFile.absolutePath,
                format = format,
                sizeBytes = 0L,
                status = DownloadStatus.QUEUED.name,
                progress = 0f,
                createdAtMs = System.currentTimeMillis(),
            ),
        )
        val data = Data.Builder()
            .putString(KEY_TRACK_ID, track.id)
            .putString(KEY_AUDIO_URI, track.audioUri)
            .putString(KEY_DEST_PATH, destFile.absolutePath)
            .build()
        val work = OneTimeWorkRequestBuilder<TrackDownloadWorker>()
            .setInputData(data)
            .build()
        WorkManager.getInstance(context).enqueueUniqueWork(
            "dl_${track.id}",
            ExistingWorkPolicy.KEEP,
            work,
        )
    }

    fun downloadsDir(): File = File(context.filesDir, "downloads").apply { mkdirs() }

    fun cacheDir(): File = File(context.cacheDir, "audio_cache").apply { mkdirs() }

    fun cacheSizeBytes(): Long = cacheDir().walkTopDown().filter { it.isFile }.sumOf { it.length() }

    fun evictCacheToLimit(maxBytes: Long) {
        val files = cacheDir().walkTopDown().filter { it.isFile }.sortedBy { it.lastModified() }.toList()
        var total = files.sumOf { it.length() }
        for (f in files) {
            if (total <= maxBytes) break
            val len = f.length()
            if (f.delete()) total -= len
        }
    }

    fun clearCache() {
        cacheDir().deleteRecursively()
        cacheDir().mkdirs()
    }

    companion object {
        const val KEY_TRACK_ID = "track_id"
        const val KEY_AUDIO_URI = "audio_uri"
        const val KEY_DEST_PATH = "dest_path"
    }
}

class TrackDownloadWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {
    override suspend fun doWork(): Result {
        val uriStr = inputData.getString(DownloadRepository.KEY_AUDIO_URI) ?: return Result.failure()
        val destPath = inputData.getString(DownloadRepository.KEY_DEST_PATH) ?: return Result.failure()
        return runCatching {
            val dest = File(destPath)
            dest.parentFile?.mkdirs()
            if (uriStr.startsWith("content://")) {
                applicationContext.contentResolver.openInputStream(android.net.Uri.parse(uriStr))?.use { input ->
                    dest.outputStream().use { output -> input.copyTo(output) }
                }
            }
            Result.success()
        }.getOrElse { Result.retry() }
    }
}
