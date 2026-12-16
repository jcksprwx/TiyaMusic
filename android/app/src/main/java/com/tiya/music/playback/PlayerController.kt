package com.tiya.music.playback

import android.content.ComponentName
import android.content.Context
import android.net.Uri
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackParameters
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.tiya.music.audio.AudioDiagnosticsMonitor
import com.tiya.music.audio.TiyaAudioProcessor
import com.tiya.music.data.datastore.SettingsStore
import com.tiya.music.data.remote.AnalyticsClient
import com.tiya.music.data.repository.MusicRepository
import com.tiya.music.domain.AudioPipelineState
import com.tiya.music.domain.EqState
import com.tiya.music.domain.RepeatMode
import com.tiya.music.domain.Track
import com.tiya.music.domain.TrackSource
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import javax.inject.Inject
import javax.inject.Singleton

data class PlaybackUiState(
    val currentTrack: Track? = null,
    val queue: List<Track> = emptyList(),
    val currentIndex: Int = -1,
    val isPlaying: Boolean = false,
    val positionMs: Long = 0L,
    val durationMs: Long = 0L,
    val shuffleEnabled: Boolean = false,
    val repeatMode: RepeatMode = RepeatMode.OFF,
    val speed: Float = 1.0f,
    val pitch: Float = 1.0f,
    val volume: Float = 1.0f,
    val sleepTimerRemainingSec: Int = 0,
    val pipeline: AudioPipelineState = AudioPipelineState(),
)

@Singleton
class PlayerController @Inject constructor(
    @ApplicationContext private val context: Context,
    private val settingsStore: SettingsStore,
    private val repository: MusicRepository,
    private val audioProcessor: TiyaAudioProcessor,
    private val diagnostics: AudioDiagnosticsMonitor,
    private val analytics: AnalyticsClient,
) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private var controller: MediaController? = null
    private var sleepJob: Job? = null

    private val _state = MutableStateFlow(PlaybackUiState())
    val state: StateFlow<PlaybackUiState> = _state.asStateFlow()

    val spectrumBands: StateFlow<FloatArray> = audioProcessor.spectrumBands

    init {
        connectController()
        startPositionTicker()
        observeDiagnostics()
    }

    private fun connectController() {
        val token = SessionToken(context, ComponentName(context, TiyaPlaybackService::class.java))
        val future = MediaController.Builder(context, token).buildAsync()
        future.addListener(
            {
                val mc = runCatching { future.get() }.getOrNull() ?: return@addListener
                controller = mc
                mc.addListener(
                    object : Player.Listener {
                        override fun onIsPlayingChanged(isPlaying: Boolean) {
                            _state.value = _state.value.copy(isPlaying = isPlaying)
                        }

                        override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) {
                            val idx = mc.currentMediaItemIndex
                            val track = _state.value.queue.getOrNull(idx)
                            _state.value = _state.value.copy(
                                currentIndex = idx,
                                currentTrack = track,
                                durationMs = mc.duration.coerceAtLeast(track?.durationMs ?: 0L),
                            )
                            track?.let {
                                scope.launch { repository.markPlayed(it) }
                                refreshPipeline(it)
                            }
                        }

                        override fun onPlaybackStateChanged(playbackState: Int) {
                            if (playbackState == Player.STATE_READY) {
                                _state.value = _state.value.copy(
                                    durationMs = mc.duration.coerceAtLeast(_state.value.currentTrack?.durationMs ?: 0L),
                                )
                            }
                        }
                    },
                )
                scope.launch { restoreSettings() }
            },
            context.mainExecutor,
        )
    }

    private suspend fun restoreSettings() {
        val s = settingsStore.settings.first()
        audioProcessor.updateEq(s.eqState)
        controller?.let { mc ->
            mc.shuffleModeEnabled = s.shuffleEnabled
            mc.repeatMode = when (s.repeatMode) {
                RepeatMode.OFF -> Player.REPEAT_MODE_OFF
                RepeatMode.ALL -> Player.REPEAT_MODE_ALL
                RepeatMode.ONE -> Player.REPEAT_MODE_ONE
            }
            mc.playbackParameters = PlaybackParameters(s.playbackSpeed, s.playbackPitch)
            mc.volume = s.volume
        }
        _state.value = _state.value.copy(
            shuffleEnabled = s.shuffleEnabled,
            repeatMode = s.repeatMode,
            speed = s.playbackSpeed,
            pitch = s.playbackPitch,
            volume = s.volume,
        )
    }

    private fun startPositionTicker() {
        scope.launch {
            while (isActive) {
                val mc = controller
                if (mc != null && _state.value.currentTrack != null) {
                    _state.value = _state.value.copy(
                        positionMs = mc.currentPosition.coerceAtLeast(0L),
                        durationMs = mc.duration.coerceAtLeast(_state.value.currentTrack?.durationMs ?: 0L),
                    )
                }
                delay(250L)
            }
        }
    }

    private fun observeDiagnostics() {
        scope.launch {
            diagnostics.route.collect {
                _state.value.currentTrack?.let(::refreshPipeline)
            }
        }
    }

    fun playQueue(tracks: List<Track>, startIndex: Int = 0) {
        if (tracks.isEmpty()) return
        val safeIdx = startIndex.coerceIn(0, tracks.lastIndex)
        val mc = controller
        val items = tracks.map(::toMediaItem)
        _state.value = _state.value.copy(
            queue = tracks,
            currentIndex = safeIdx,
            currentTrack = tracks[safeIdx],
            isPlaying = true,
        )
        mc?.setMediaItems(items, safeIdx, 0L)
        mc?.prepare()
        mc?.play()
        refreshPipeline(tracks[safeIdx])
        scope.launch {
            repository.saveQueue(tracks)
            repository.markPlayed(tracks[safeIdx])
            settingsStore.saveSession(tracks[safeIdx].id, 0L)
        }
        analytics.trackEvent("app_open")
    }

    fun addToQueue(track: Track) {
        val updated = _state.value.queue + track
        _state.value = _state.value.copy(queue = updated)
        controller?.addMediaItem(toMediaItem(track))
        scope.launch { repository.saveQueue(updated) }
    }

    fun playNext(track: Track) {
        val cur = _state.value.queue.toMutableList()
        val insertAt = (_state.value.currentIndex + 1).coerceIn(0, cur.size)
        cur.add(insertAt, track)
        _state.value = _state.value.copy(queue = cur)
        controller?.addMediaItem(insertAt, toMediaItem(track))
        scope.launch { repository.saveQueue(cur) }
    }

    fun removeFromQueue(index: Int) {
        val cur = _state.value.queue.toMutableList()
        if (index !in cur.indices) return
        cur.removeAt(index)
        _state.value = _state.value.copy(queue = cur)
        controller?.removeMediaItem(index)
        scope.launch { repository.saveQueue(cur) }
    }

    fun togglePlayPause() {
        val mc = controller ?: return
        if (mc.isPlaying) mc.pause() else mc.play()
    }

    fun next() {
        controller?.seekToNextMediaItem()
    }

    fun previous() {
        controller?.seekToPreviousMediaItem()
    }

    fun seekTo(ms: Long) {
        controller?.seekTo(ms.coerceAtLeast(0L))
        _state.value = _state.value.copy(positionMs = ms.coerceAtLeast(0L))
    }

    fun skipBy(deltaMs: Long) {
        val target = (_state.value.positionMs + deltaMs).coerceIn(0L, _state.value.durationMs.coerceAtLeast(0L))
        seekTo(target)
    }

    fun toggleShuffle() {
        val next = !_state.value.shuffleEnabled
        controller?.shuffleModeEnabled = next
        _state.value = _state.value.copy(shuffleEnabled = next)
        scope.launch { settingsStore.updatePlayback(shuffle = next) }
    }

    fun cycleRepeat() {
        val next = when (_state.value.repeatMode) {
            RepeatMode.OFF -> RepeatMode.ALL
            RepeatMode.ALL -> RepeatMode.ONE
            RepeatMode.ONE -> RepeatMode.OFF
        }
        controller?.repeatMode = when (next) {
            RepeatMode.OFF -> Player.REPEAT_MODE_OFF
            RepeatMode.ALL -> Player.REPEAT_MODE_ALL
            RepeatMode.ONE -> Player.REPEAT_MODE_ONE
        }
        _state.value = _state.value.copy(repeatMode = next)
        scope.launch { settingsStore.updatePlayback(repeat = next) }
    }

    fun setSpeedAndPitch(speed: Float, pitch: Float) {
        val s = speed.coerceIn(0.5f, 2.0f)
        val p = pitch.coerceIn(0.5f, 2.0f)
        controller?.playbackParameters = PlaybackParameters(s, p)
        _state.value = _state.value.copy(speed = s, pitch = p)
        _state.value.currentTrack?.let(::refreshPipeline)
        scope.launch { settingsStore.updatePlayback(speed = s, pitch = p) }
    }

    fun setVolume(v: Float) {
        val clamped = v.coerceIn(0f, 1f)
        controller?.volume = clamped
        _state.value = _state.value.copy(volume = clamped)
        _state.value.currentTrack?.let(::refreshPipeline)
        scope.launch { settingsStore.updatePlayback(volume = clamped) }
    }

    fun setSleepTimerMinutes(minutes: Int) {
        sleepJob?.cancel()
        if (minutes <= 0) {
            _state.value = _state.value.copy(sleepTimerRemainingSec = 0)
            return
        }
        sleepJob = scope.launch {
            var remaining = minutes * 60
            while (remaining > 0 && isActive) {
                _state.value = _state.value.copy(sleepTimerRemainingSec = remaining)
                delay(1000L)
                remaining--
            }
            _state.value = _state.value.copy(sleepTimerRemainingSec = 0)
            controller?.pause()
        }
    }

    fun updateEq(eq: EqState) {
        audioProcessor.updateEq(eq)
        _state.value.currentTrack?.let(::refreshPipeline)
    }

    private fun refreshPipeline(track: Track) {
        val route = diagnostics.route.value
        val ext = track.mimeType?.substringAfter('/')?.uppercase()
            ?: track.audioUri.substringAfterLast('.', "").uppercase().ifBlank { "OPUS" }
        val lossless = ext in setOf("FLAC", "WAV", "ALAC")
        val srcRate = if (track.sampleRateHz > 0) track.sampleRateHz else 48000
        val outRate = route.maxSampleRateHz.coerceAtLeast(44100)
        val resampled = srcRate != outRate
        val eq = scope.let {
            val parts = mutableListOf<String>()
            if (_state.value.speed != 1.0f) parts.add("Tempo")
            if (parts.isEmpty()) "Active DSP (Float32)" else parts.joinToString(" · ")
        }
        _state.value = _state.value.copy(
            pipeline = AudioPipelineState(
                codec = ext,
                decoderName = if (lossless) "Symphonia / MediaCodec Lossless" else "Media3 / Symphonia",
                provider = when (track.source) {
                    TrackSource.LOCAL -> "Local Storage"
                    TrackSource.DOWNLOADED -> "Offline Download"
                    TrackSource.YOUTUBE_MUSIC -> "YouTube Music"
                },
                qualityTier = if (lossless || track.bitrateKbps >= 250) "HIGH QUALITY" else "STANDARD QUALITY",
                sourceSampleRateHz = srcRate,
                sourceBitDepth = if (track.bitDepth > 0) track.bitDepth else if (lossless) 24 else 16,
                bitrateKbps = if (track.bitrateKbps > 0) track.bitrateKbps else 128,
                channels = track.channels.coerceAtLeast(1),
                outputDeviceName = route.deviceName,
                outputDeviceType = route.deviceTypeLabel,
                outputSampleRateHz = outRate,
                outputBitDepth = if (route.supportsFloat) 32 else 16,
                outputFormatLabel = if (route.supportsFloat) "Float32" else "PCM 16-bit",
                directOutputAvailable = route.isUsbDac,
                resampled = resampled,
                resamplerType = if (resampled) "Android AudioTrack / Sinc" else "None",
                dspEffectsSummary = eq,
                tempo = _state.value.speed,
                volumePercent = (_state.value.volume * 100).toInt(),
                bufferMs = 250,
                isLossless = lossless,
            ),
        )
    }

    private fun toMediaItem(track: Track): MediaItem {
        val metadata = MediaMetadata.Builder()
            .setTitle(track.title)
            .setArtist(track.artist)
            .setAlbumTitle(track.album)
            .setArtworkUri(track.artworkUri?.let(Uri::parse))
            .build()
        return MediaItem.Builder()
            .setMediaId(track.id)
            .setUri(track.audioUri)
            .setMediaMetadata(metadata)
            .build()
    }
}
