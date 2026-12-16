package com.tiya.music.data.repository

import android.net.Uri
import com.tiya.music.data.db.LyricsCacheEntity
import com.tiya.music.data.db.LyricsDao
import com.tiya.music.data.db.PlaylistDao
import com.tiya.music.data.db.PlaylistEntity
import com.tiya.music.data.db.PlaylistTrackCrossRef
import com.tiya.music.data.db.QueueDao
import com.tiya.music.data.db.TrackDao
import com.tiya.music.data.db.TrackEntity
import com.tiya.music.data.remote.YouTubeMusicClient
import com.tiya.music.domain.LyricsDocument
import com.tiya.music.domain.Playlist
import com.tiya.music.domain.Track
import com.tiya.music.domain.TrackSource
import com.tiya.music.library.LocalLibraryScanner
import com.tiya.music.lyrics.LyricsParser
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import java.util.UUID
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class MusicRepository @Inject constructor(
    private val trackDao: TrackDao,
    private val playlistDao: PlaylistDao,
    private val queueDao: QueueDao,
    private val lyricsDao: LyricsDao,
    private val scanner: LocalLibraryScanner,
    private val ytmClient: YouTubeMusicClient,
) {
    val allTracks: Flow<List<Track>> = trackDao.observeAll().map { it.map(::toDomain) }
    val favorites: Flow<List<Track>> = trackDao.observeFavorites().map { it.map(::toDomain) }
    val recentlyPlayed: Flow<List<Track>> = trackDao.observeRecentlyPlayed().map { it.map(::toDomain) }
    val recentlyAdded: Flow<List<Track>> = trackDao.observeRecentlyAdded().map { it.map(::toDomain) }
    val queue: Flow<List<Track>> = queueDao.observeQueue().map { it.map(::toDomain) }
    val playlists: Flow<List<Playlist>> = playlistDao.observePlaylists().map { list ->
        list.map {
            Playlist(
                id = it.id,
                name = it.name,
                description = it.description,
                artworkUri = it.artworkUri,
                trackCount = playlistDao.countTracks(it.id),
                isRemote = it.isRemote,
            )
        }
    }

    fun observePlaylistTracks(playlistId: String): Flow<List<Track>> =
        playlistDao.observeTracksForPlaylist(playlistId).map { it.map(::toDomain) }

    fun searchLocal(query: String): Flow<List<Track>> =
        trackDao.search(query).map { it.map(::toDomain) }

    suspend fun searchOnline(query: String): List<Track> = ytmClient.searchTracks(query)

    suspend fun refreshLocalLibrary(safFolderUris: Set<String>): Int {
        val ms = scanner.scanMediaStore()
        val saf = safFolderUris.flatMap { scanner.scanSafFolder(Uri.parse(it)) }
        val merged = (ms + saf).distinctBy { it.audioUri }
        if (merged.isNotEmpty()) {
            trackDao.upsertAll(merged.map(::toEntity))
        }
        return merged.size
    }

    suspend fun toggleFavorite(track: Track) {
        if (trackDao.getById(track.id) == null) {
            trackDao.upsertAll(listOf(toEntity(track)))
        }
        trackDao.setFavorite(track.id, !track.isFavorite)
    }

    suspend fun markPlayed(track: Track) {
        if (trackDao.getById(track.id) == null) {
            trackDao.upsertAll(listOf(toEntity(track)))
        }
        trackDao.markPlayed(track.id, System.currentTimeMillis())
    }

    suspend fun saveQueue(tracks: List<Track>) {
        if (tracks.isNotEmpty()) {
            trackDao.upsertAll(tracks.map(::toEntity))
        }
        queueDao.replaceQueue(tracks.map { it.id })
    }

    suspend fun createPlaylist(name: String, description: String = ""): String {
        val id = "pl_${UUID.randomUUID()}"
        playlistDao.upsertPlaylist(
            PlaylistEntity(
                id = id,
                name = name.trim(),
                description = description.trim(),
                artworkUri = null,
                createdAtMs = System.currentTimeMillis(),
            ),
        )
        return id
    }

    suspend fun renamePlaylist(id: String, name: String) = playlistDao.renamePlaylist(id, name.trim())

    suspend fun deletePlaylist(id: String) = playlistDao.deletePlaylist(id)

    suspend fun addTrackToPlaylist(playlistId: String, track: Track) {
        if (trackDao.getById(track.id) == null) {
            trackDao.upsertAll(listOf(toEntity(track)))
        }
        val count = playlistDao.countTracks(playlistId)
        playlistDao.insertCrossRefs(
            listOf(PlaylistTrackCrossRef(playlistId, track.id, count, System.currentTimeMillis())),
        )
    }

    suspend fun removeTrackFromPlaylist(playlistId: String, trackId: String) {
        playlistDao.removeTrack(playlistId, trackId)
    }

    suspend fun exportPlaylistCsv(tracks: List<Track>): String = formatPlaylistCsv(tracks)

    companion object {
        fun formatPlaylistCsv(tracks: List<Track>): String {
            val sb = StringBuilder("Title,Artist,Album,DurationMs\n")
            for (t in tracks) {
                sb.append("\"${t.title.replace("\"", "\"\"")}\",")
                sb.append("\"${t.artist.replace("\"", "\"\"")}\",")
                sb.append("\"${t.album.replace("\"", "\"\"")}\",")
                sb.append("${t.durationMs}\n")
            }
            return sb.toString()
        }
    }

    suspend fun getOrFetchLyrics(track: Track): LyricsDocument? {
        val cached = lyricsDao.get(track.id)
        if (cached != null) {
            return LyricsParser.parse(track.id, cached.provider, cached.rawContent, cached.offsetMs)
        }
        val durationSec = (track.durationMs / 1000L).toInt().coerceAtLeast(0)
        val raw = ytmClient.fetchLrclibLyrics(track.title, track.artist, durationSec) ?: return null
        val doc = LyricsParser.parse(track.id, "LRCLIB", raw)
        lyricsDao.upsert(
            LyricsCacheEntity(
                trackId = track.id,
                provider = doc.provider,
                syncType = doc.syncType.name,
                rawContent = raw,
                offsetMs = 0L,
                updatedAtMs = System.currentTimeMillis(),
            ),
        )
        return doc
    }

    suspend fun updateLyricsOffset(trackId: String, offsetMs: Long) {
        lyricsDao.updateOffset(trackId, offsetMs)
    }

    private fun toDomain(e: TrackEntity) = Track(
        id = e.id,
        title = e.title,
        artist = e.artist,
        album = e.album,
        durationMs = e.durationMs,
        artworkUri = e.artworkUri,
        audioUri = e.audioUri,
        source = runCatching { TrackSource.valueOf(e.source) }.getOrDefault(TrackSource.LOCAL),
        mimeType = e.mimeType,
        sampleRateHz = e.sampleRateHz,
        bitrateKbps = e.bitrateKbps,
        bitDepth = e.bitDepth,
        channels = e.channels,
        isFavorite = e.isFavorite,
        addedAtMs = e.addedAtMs,
    )

    private fun toEntity(t: Track) = TrackEntity(
        id = t.id,
        title = t.title,
        artist = t.artist,
        album = t.album,
        durationMs = t.durationMs,
        artworkUri = t.artworkUri,
        audioUri = t.audioUri,
        source = t.source.name,
        mimeType = t.mimeType,
        sampleRateHz = t.sampleRateHz,
        bitrateKbps = t.bitrateKbps,
        bitDepth = t.bitDepth,
        channels = t.channels,
        isFavorite = t.isFavorite,
        addedAtMs = t.addedAtMs,
    )
}
