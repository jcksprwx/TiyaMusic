package com.tiya.music.ui

import android.net.Uri
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.tiya.music.data.datastore.SettingsStore
import com.tiya.music.data.datastore.UserSettings
import com.tiya.music.data.remote.AnalyticsClient
import com.tiya.music.data.remote.YouTubeMusicClient
import com.tiya.music.data.repository.MusicRepository
import com.tiya.music.domain.AnalyticsOverview
import com.tiya.music.domain.DownloadRecord
import com.tiya.music.domain.EqPreset
import com.tiya.music.domain.EqState
import com.tiya.music.domain.LyricsDocument
import com.tiya.music.domain.Playlist
import com.tiya.music.domain.ThemeMode
import com.tiya.music.domain.Track
import com.tiya.music.downloads.DownloadRepository
import com.tiya.music.playback.PlaybackUiState
import com.tiya.music.playback.PlayerController
import dagger.hilt.android.lifecycle.HiltViewModel
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import javax.inject.Inject

@OptIn(ExperimentalCoroutinesApi::class)
@HiltViewModel
class TiyaViewModel @Inject constructor(
    private val repository: MusicRepository,
    private val settingsStore: SettingsStore,
    private val downloadRepository: DownloadRepository,
    private val ytmClient: YouTubeMusicClient,
    private val analyticsClient: AnalyticsClient,
    val player: PlayerController,
) : ViewModel() {

    val settings: StateFlow<UserSettings> = settingsStore.settings
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), UserSettings())

    val playback: StateFlow<PlaybackUiState> = player.state
    val spectrum: StateFlow<FloatArray> = player.spectrumBands
    val analytics: StateFlow<AnalyticsOverview> = analyticsClient.overview

    val allTracks: StateFlow<List<Track>> = repository.allTracks
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), emptyList())

    val favorites: StateFlow<List<Track>> = repository.favorites
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), emptyList())

    val recentlyPlayed: StateFlow<List<Track>> = repository.recentlyPlayed
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), emptyList())

    val recentlyAdded: StateFlow<List<Track>> = repository.recentlyAdded
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), emptyList())

    val playlists: StateFlow<List<Playlist>> = repository.playlists
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), emptyList())

    val downloads: StateFlow<List<DownloadRecord>> = downloadRepository.downloads
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), emptyList())

    private val _searchQuery = MutableStateFlow("")
    val searchQuery: StateFlow<String> = _searchQuery.asStateFlow()

    val localSearchResults: StateFlow<List<Track>> = _searchQuery
        .flatMapLatest { q -> if (q.isBlank()) flowOf(emptyList()) else repository.searchLocal(q) }
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5000), emptyList())

    private val _onlineSearchResults = MutableStateFlow<List<Track>>(emptyList())
    val onlineSearchResults: StateFlow<List<Track>> = _onlineSearchResults.asStateFlow()

    private val _isSearchingOnline = MutableStateFlow(false)
    val isSearchingOnline: StateFlow<Boolean> = _isSearchingOnline.asStateFlow()

    private val _lyrics = MutableStateFlow<LyricsDocument?>(null)
    val lyrics: StateFlow<LyricsDocument?> = _lyrics.asStateFlow()

    private val _scanCount = MutableStateFlow<Int?>(null)
    val scanCount: StateFlow<Int?> = _scanCount.asStateFlow()

    init {
        viewModelScope.launch {
            playback.collect { pb ->
                pb.currentTrack?.let { t ->
                    if (_lyrics.value?.trackId != t.id) {
                        _lyrics.value = repository.getOrFetchLyrics(t)
                    }
                }
            }
        }
    }

    fun refreshLocalLibrary() {
        viewModelScope.launch {
            _scanCount.value = repository.refreshLocalLibrary(settings.value.safFolderUris)
        }
    }

    fun addSafFolder(uri: Uri) {
        viewModelScope.launch {
            settingsStore.addSafFolder(uri.toString())
            refreshLocalLibrary()
        }
    }

    fun onSearchQueryChanged(q: String) {
        _searchQuery.value = q
    }

    fun searchOnline() {
        val q = _searchQuery.value.trim()
        if (q.isEmpty()) return
        viewModelScope.launch {
            _isSearchingOnline.value = true
            _onlineSearchResults.value = repository.searchOnline(q)
            _isSearchingOnline.value = false
            analyticsClient.trackEvent("search_used")
        }
    }

    fun toggleFavorite(track: Track) {
        viewModelScope.launch { repository.toggleFavorite(track) }
    }

    fun createPlaylist(name: String, description: String = "") {
        if (name.isBlank()) return
        viewModelScope.launch {
            repository.createPlaylist(name, description)
            analyticsClient.trackEvent("playlist_created")
        }
    }

    fun renamePlaylist(id: String, name: String) {
        if (name.isBlank()) return
        viewModelScope.launch { repository.renamePlaylist(id, name) }
    }

    fun deletePlaylist(id: String) {
        viewModelScope.launch { repository.deletePlaylist(id) }
    }

    fun addTrackToPlaylist(playlistId: String, track: Track) {
        viewModelScope.launch { repository.addTrackToPlaylist(playlistId, track) }
    }

    fun removeTrackFromPlaylist(playlistId: String, trackId: String) {
        viewModelScope.launch { repository.removeTrackFromPlaylist(playlistId, trackId) }
    }

    fun observePlaylistTracks(playlistId: String) = repository.observePlaylistTracks(playlistId)

    fun enqueueDownload(track: Track) {
        viewModelScope.launch {
            downloadRepository.enqueueDownload(track, settings.value.downloadFormat)
            analyticsClient.trackEvent("download_started")
        }
    }

    fun adjustLyricsOffset(deltaMs: Long) {
        val doc = _lyrics.value ?: return
        val updated = doc.copy(offsetMs = doc.offsetMs + deltaMs)
        _lyrics.value = updated
        viewModelScope.launch { repository.updateLyricsOffset(doc.trackId, updated.offsetMs) }
    }

    fun updateEq(eq: EqState) {
        player.updateEq(eq)
        viewModelScope.launch { settingsStore.updateEq(eq) }
    }

    fun applyEqPreset(preset: EqPreset) {
        val cur = settings.value.eqState
        updateEq(cur.copy(enabled = true, bandsDb = preset.gains, activePreset = preset.name))
    }

    fun updateTheme(mode: ThemeMode? = null, presetId: String? = null, dynamicArt: Boolean? = null) {
        viewModelScope.launch { settingsStore.updateTheme(mode, presetId, dynamicArt) }
    }

    fun updateVisuals(visualizer: Boolean? = null, vinyl: Boolean? = null) {
        viewModelScope.launch { settingsStore.updateVisuals(visualizer, vinyl) }
    }

    fun updateDownloadFormat(format: String) {
        viewModelScope.launch { settingsStore.updateDownloads(format = format) }
    }

    fun clearCache() {
        downloadRepository.clearCache()
    }

    fun isYtmSignedIn(): Boolean = ytmClient.isSignedIn()

    fun saveYtmCookie(cookie: String) {
        ytmClient.saveCookie(cookie)
    }

    fun signOutYtm() {
        ytmClient.signOut()
    }
}
