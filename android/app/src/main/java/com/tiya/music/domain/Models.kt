package com.tiya.music.domain

enum class RepeatMode {
    OFF, ALL, ONE
}

enum class TrackSource {
    LOCAL, YOUTUBE_MUSIC, DOWNLOADED
}

data class Track(
    val id: String,
    val title: String,
    val artist: String,
    val album: String = "",
    val durationMs: Long = 0L,
    val artworkUri: String? = null,
    val audioUri: String = "",
    val source: TrackSource = TrackSource.LOCAL,
    val mimeType: String? = null,
    val sampleRateHz: Int = 0,
    val bitrateKbps: Int = 0,
    val bitDepth: Int = 0,
    val channels: Int = 2,
    val isFavorite: Boolean = false,
    val addedAtMs: Long = 0L,
)

data class Playlist(
    val id: String,
    val name: String,
    val description: String = "",
    val artworkUri: String? = null,
    val trackCount: Int = 0,
    val totalDurationMs: Long = 0L,
    val isRemote: Boolean = false,
)

data class WordSpan(
    val startMs: Long,
    val endMs: Long,
    val text: String,
)

data class LyricsLine(
    val startMs: Long,
    val endMs: Long,
    val text: String,
    val translation: String? = null,
    val romanization: String? = null,
    val words: List<WordSpan> = emptyList(),
)

enum class LyricsSyncType {
    NONE, LINE, WORD
}

data class LyricsDocument(
    val trackId: String,
    val provider: String,
    val syncType: LyricsSyncType,
    val lines: List<LyricsLine>,
    val offsetMs: Long = 0L,
)

data class EqPreset(
    val name: String,
    val gains: List<Float>,
)

data class EqState(
    val enabled: Boolean = false,
    val preampDb: Float = 0f,
    val balance: Float = 0f,
    val limiterEnabled: Boolean = true,
    val reverbAmount: Int = 0,
    val crossfeedEnabled: Boolean = false,
    val bandsDb: List<Float> = List(10) { 0f },
    val activePreset: String = "Flat",
) {
    companion object {
        val BAND_FREQUENCIES_HZ = listOf(
            31.25f, 62.5f, 125f, 250f, 500f, 1000f, 2000f, 4000f, 8000f, 16000f,
        )
        val BAND_LABELS = listOf("31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k")

        val BUILTIN_PRESETS = listOf(
            EqPreset("Flat", listOf(0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f)),
            EqPreset("Bass boost", listOf(6f, 5f, 4f, 2f, 0.5f, 0f, 0f, 0f, 0f, 0f)),
            EqPreset("Treble boost", listOf(0f, 0f, 0f, 0f, 0f, 0.5f, 2f, 4f, 5f, 6f)),
            EqPreset("Vocal", listOf(-2f, -2f, -1f, 0f, 2f, 3f, 3f, 2f, 0f, -1f)),
            EqPreset("Rock", listOf(4f, 3f, 2f, 0f, -1f, -1f, 1f, 2f, 3f, 4f)),
            EqPreset("Pop", listOf(-1f, 1f, 2f, 3f, 2f, 0f, -1f, -1f, 1f, 1f)),
            EqPreset("Electronic", listOf(5f, 4f, 1f, 0f, -2f, 0f, 1f, 2f, 4f, 5f)),
            EqPreset("Acoustic", listOf(3f, 3f, 2f, 1f, 1f, 1f, 2f, 3f, 2f, 2f)),
            EqPreset("Classical", listOf(3f, 2f, 1f, 0f, 0f, 0f, -1f, 1f, 2f, 3f)),
            EqPreset("Late night", listOf(5f, 4f, 2f, 0f, 0f, 0f, 0f, 1f, 3f, 4f)),
        )
    }
}

data class AudioPipelineState(
    val codec: String = "—",
    val decoderName: String = "Media3 / Symphonia",
    val provider: String = "Local Library",
    val qualityTier: String = "STANDARD QUALITY",
    val sourceSampleRateHz: Int = 0,
    val sourceBitDepth: Int = 16,
    val bitrateKbps: Int = 0,
    val channels: Int = 2,
    val outputDeviceName: String = "Phone Speaker",
    val outputDeviceType: String = "Built-in",
    val outputSampleRateHz: Int = 48000,
    val outputBitDepth: Int = 32,
    val outputFormatLabel: String = "Float32",
    val directOutputAvailable: Boolean = false,
    val resampled: Boolean = false,
    val resamplerType: String = "None",
    val dspEffectsSummary: String = "Bypassed",
    val tempo: Float = 1.0f,
    val volumePercent: Int = 100,
    val bufferMs: Int = 250,
    val isLossless: Boolean = false,
)

enum class ThemeMode { SYSTEM, DARK, LIGHT }

data class ThemePreset(
    val id: String,
    val name: String,
    val accentHex: Long,
    val surfaceHex: Long,
    val isDark: Boolean = true,
)

data class DownloadRecord(
    val trackId: String,
    val title: String,
    val artist: String,
    val localPath: String,
    val format: String,
    val sizeBytes: Long,
    val status: DownloadStatus,
    val progress: Float = 0f,
    val createdAtMs: Long = System.currentTimeMillis(),
)

enum class DownloadStatus {
    QUEUED, DOWNLOADING, COMPLETED, FAILED
}

data class AnalyticsOverview(
    val onlineTotal: Int = 0,
    val windowsOnline: Int = 0,
    val androidOnline: Int = 0,
    val webOnline: Int = 0,
    val totalSessions: Long = 0,
)
