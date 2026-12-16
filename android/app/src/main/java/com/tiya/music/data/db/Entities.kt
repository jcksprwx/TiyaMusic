package com.tiya.music.data.db

import androidx.room.Entity
import androidx.room.ForeignKey
import androidx.room.Index
import androidx.room.PrimaryKey

@Entity(tableName = "tracks")
data class TrackEntity(
    @PrimaryKey val id: String,
    val title: String,
    val artist: String,
    val album: String,
    val durationMs: Long,
    val artworkUri: String?,
    val audioUri: String,
    val source: String,
    val mimeType: String?,
    val sampleRateHz: Int,
    val bitrateKbps: Int,
    val bitDepth: Int,
    val channels: Int,
    val isFavorite: Boolean,
    val addedAtMs: Long,
    val lastPlayedAtMs: Long = 0L,
)

@Entity(tableName = "playlists")
data class PlaylistEntity(
    @PrimaryKey val id: String,
    val name: String,
    val description: String,
    val artworkUri: String?,
    val createdAtMs: Long,
    val isRemote: Boolean = false,
)

@Entity(
    tableName = "playlist_tracks",
    primaryKeys = ["playlistId", "trackId"],
    foreignKeys = [
        ForeignKey(
            entity = PlaylistEntity::class,
            parentColumns = ["id"],
            childColumns = ["playlistId"],
            onDelete = ForeignKey.CASCADE,
        ),
    ],
    indices = [Index("playlistId"), Index("trackId")],
)
data class PlaylistTrackCrossRef(
    val playlistId: String,
    val trackId: String,
    val position: Int,
    val addedAtMs: Long,
)

@Entity(tableName = "queue_items")
data class QueueItemEntity(
    @PrimaryKey val position: Int,
    val trackId: String,
)

@Entity(tableName = "lyrics_cache")
data class LyricsCacheEntity(
    @PrimaryKey val trackId: String,
    val provider: String,
    val syncType: String,
    val rawContent: String,
    val offsetMs: Long,
    val updatedAtMs: Long,
)

@Entity(tableName = "downloads")
data class DownloadEntity(
    @PrimaryKey val trackId: String,
    val title: String,
    val artist: String,
    val localPath: String,
    val format: String,
    val sizeBytes: Long,
    val status: String,
    val progress: Float,
    val createdAtMs: Long,
)
