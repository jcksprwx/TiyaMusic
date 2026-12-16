package com.tiya.music.library

import android.content.ContentUris
import android.content.Context
import android.media.MediaExtractor
import android.media.MediaFormat
import android.net.Uri
import android.provider.MediaStore
import androidx.documentfile.provider.DocumentFile
import com.tiya.music.domain.Track
import com.tiya.music.domain.TrackSource
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class LocalLibraryScanner @Inject constructor(
    @ApplicationContext private val context: Context,
) {
    private val audioExtensions = setOf("flac", "wav", "mp3", "aac", "m4a", "alac", "ogg", "opus", "mp4", "m4b")

    suspend fun scanMediaStore(): List<Track> = withContext(Dispatchers.IO) {
        val tracks = mutableListOf<Track>()
        val collection = MediaStore.Audio.Media.EXTERNAL_CONTENT_URI
        val projection = arrayOf(
            MediaStore.Audio.Media._ID,
            MediaStore.Audio.Media.TITLE,
            MediaStore.Audio.Media.ARTIST,
            MediaStore.Audio.Media.ALBUM,
            MediaStore.Audio.Media.ALBUM_ID,
            MediaStore.Audio.Media.DURATION,
            MediaStore.Audio.Media.MIME_TYPE,
            MediaStore.Audio.Media.DATE_ADDED,
        )
        val selection = "${MediaStore.Audio.Media.IS_MUSIC} != 0"
        context.contentResolver.query(
            collection,
            projection,
            selection,
            null,
            "${MediaStore.Audio.Media.TITLE} ASC",
        )?.use { c ->
            val idCol = c.getColumnIndexOrThrow(MediaStore.Audio.Media._ID)
            val titleCol = c.getColumnIndexOrThrow(MediaStore.Audio.Media.TITLE)
            val artistCol = c.getColumnIndexOrThrow(MediaStore.Audio.Media.ARTIST)
            val albumCol = c.getColumnIndexOrThrow(MediaStore.Audio.Media.ALBUM)
            val albumIdCol = c.getColumnIndexOrThrow(MediaStore.Audio.Media.ALBUM_ID)
            val durCol = c.getColumnIndexOrThrow(MediaStore.Audio.Media.DURATION)
            val mimeCol = c.getColumnIndexOrThrow(MediaStore.Audio.Media.MIME_TYPE)
            val addedCol = c.getColumnIndexOrThrow(MediaStore.Audio.Media.DATE_ADDED)

            while (c.moveToNext()) {
                val id = c.getLong(idCol)
                val contentUri = ContentUris.withAppendedId(collection, id)
                val albumId = c.getLong(albumIdCol)
                val artUri = ContentUris.withAppendedId(
                    Uri.parse("content://media/external/audio/albumart"),
                    albumId,
                ).toString()

                tracks.add(
                    Track(
                        id = "ms:$id",
                        title = c.getString(titleCol).orEmpty().ifBlank { "Unknown Track" },
                        artist = c.getString(artistCol).orEmpty().ifBlank { "Unknown Artist" },
                        album = c.getString(albumCol).orEmpty(),
                        durationMs = c.getLong(durCol).coerceAtLeast(0L),
                        artworkUri = artUri,
                        audioUri = contentUri.toString(),
                        source = TrackSource.LOCAL,
                        mimeType = c.getString(mimeCol),
                        addedAtMs = c.getLong(addedCol) * 1000L,
                    ),
                )
            }
        }
        tracks
    }

    suspend fun scanSafFolder(treeUri: Uri): List<Track> = withContext(Dispatchers.IO) {
        val root = DocumentFile.fromTreeUri(context, treeUri) ?: return@withContext emptyList()
        val found = mutableListOf<Track>()
        walkFolder(root, found)
        found
    }

    private fun walkFolder(dir: DocumentFile, out: MutableList<Track>) {
        for (child in dir.listFiles()) {
            if (child.isDirectory) {
                walkFolder(child, out)
            } else if (child.isFile) {
                val name = child.name ?: continue
                val ext = name.substringAfterLast('.', "").lowercase()
                if (ext in audioExtensions) {
                    val (rate, ch) = probeAudioFormat(child.uri)
                    out.add(
                        Track(
                            id = "saf:${child.uri}",
                            title = name.substringBeforeLast('.'),
                            artist = "Local File",
                            album = dir.name ?: "",
                            audioUri = child.uri.toString(),
                            source = TrackSource.LOCAL,
                            mimeType = child.type ?: "audio/$ext",
                            sampleRateHz = rate,
                            channels = ch,
                            addedAtMs = child.lastModified(),
                        ),
                    )
                }
            }
        }
    }

    private fun probeAudioFormat(uri: Uri): Pair<Int, Int> {
        val extractor = MediaExtractor()
        return try {
            extractor.setDataSource(context, uri, null)
            for (i in 0 until extractor.trackCount) {
                val fmt = extractor.getTrackFormat(i)
                val mime = fmt.getString(MediaFormat.KEY_MIME) ?: continue
                if (mime.startsWith("audio/")) {
                    val sr = if (fmt.containsKey(MediaFormat.KEY_SAMPLE_RATE)) fmt.getInteger(MediaFormat.KEY_SAMPLE_RATE) else 0
                    val ch = if (fmt.containsKey(MediaFormat.KEY_CHANNEL_COUNT)) fmt.getInteger(MediaFormat.KEY_CHANNEL_COUNT) else 2
                    return sr to ch
                }
            }
            0 to 2
        } catch (_: Throwable) {
            0 to 2
        } finally {
            extractor.release()
        }
    }
}
