package com.tiya.music.data.datastore

import android.content.Context
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.longPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.core.stringSetPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import com.tiya.music.domain.EqState
import com.tiya.music.domain.RepeatMode
import com.tiya.music.domain.ThemeMode
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import javax.inject.Inject
import javax.inject.Singleton

private val Context.tiyaDataStore by preferencesDataStore(name = "tiyamusic_prefs")

data class UserSettings(
    val themeMode: ThemeMode = ThemeMode.DARK,
    val themePresetId: String = "tiyamusic",
    val dynamicArtworkColors: Boolean = true,
    val customAccentHex: Long = 0xFFFB7185L,
    val visualizerEnabled: Boolean = true,
    val vinylSkinEnabled: Boolean = false,
    val gaplessEnabled: Boolean = true,
    val shuffleEnabled: Boolean = false,
    val repeatMode: RepeatMode = RepeatMode.OFF,
    val playbackSpeed: Float = 1.0f,
    val playbackPitch: Float = 1.0f,
    val volume: Float = 1.0f,
    val lastTrackId: String? = null,
    val lastPositionMs: Long = 0L,
    val downloadFormat: String = "M4A",
    val maxCacheMb: Int = 1024,
    val safFolderUris: Set<String> = emptySet(),
    val eqState: EqState = EqState(),
)

@Singleton
class SettingsStore @Inject constructor(
    @ApplicationContext private val context: Context,
) {
    private object Keys {
        val THEME_MODE = stringPreferencesKey("theme_mode")
        val THEME_PRESET = stringPreferencesKey("theme_preset")
        val DYNAMIC_ART = booleanPreferencesKey("dynamic_art")
        val CUSTOM_ACCENT = longPreferencesKey("custom_accent")
        val VISUALIZER = booleanPreferencesKey("visualizer")
        val VINYL_SKIN = booleanPreferencesKey("vinyl_skin")
        val GAPLESS = booleanPreferencesKey("gapless")
        val SHUFFLE = booleanPreferencesKey("shuffle")
        val REPEAT = stringPreferencesKey("repeat")
        val SPEED = floatPreferencesKey("speed")
        val PITCH = floatPreferencesKey("pitch")
        val VOLUME = floatPreferencesKey("volume")
        val LAST_TRACK = stringPreferencesKey("last_track")
        val LAST_POS = longPreferencesKey("last_pos")
        val DOWNLOAD_FORMAT = stringPreferencesKey("download_format")
        val MAX_CACHE_MB = intPreferencesKey("max_cache_mb")
        val SAF_FOLDERS = stringSetPreferencesKey("saf_folders")
        val EQ_ENABLED = booleanPreferencesKey("eq_enabled")
        val EQ_PREAMP = floatPreferencesKey("eq_preamp")
        val EQ_BALANCE = floatPreferencesKey("eq_balance")
        val EQ_LIMITER = booleanPreferencesKey("eq_limiter")
        val EQ_REVERB = intPreferencesKey("eq_reverb")
        val EQ_CROSSFEED = booleanPreferencesKey("eq_crossfeed")
        val EQ_BANDS = stringPreferencesKey("eq_bands")
        val EQ_PRESET = stringPreferencesKey("eq_preset")
    }

    val settings: Flow<UserSettings> = context.tiyaDataStore.data.map { p ->
        val bands = p[Keys.EQ_BANDS]
            ?.split(",")
            ?.mapNotNull { it.toFloatOrNull() }
            ?.takeIf { it.size == 10 }
            ?: List(10) { 0f }

        UserSettings(
            themeMode = p[Keys.THEME_MODE]?.let { runCatching { ThemeMode.valueOf(it) }.getOrNull() } ?: ThemeMode.DARK,
            themePresetId = p[Keys.THEME_PRESET] ?: "tiyamusic",
            dynamicArtworkColors = p[Keys.DYNAMIC_ART] ?: true,
            customAccentHex = p[Keys.CUSTOM_ACCENT] ?: 0xFFFB7185L,
            visualizerEnabled = p[Keys.VISUALIZER] ?: true,
            vinylSkinEnabled = p[Keys.VINYL_SKIN] ?: false,
            gaplessEnabled = p[Keys.GAPLESS] ?: true,
            shuffleEnabled = p[Keys.SHUFFLE] ?: false,
            repeatMode = p[Keys.REPEAT]?.let { runCatching { RepeatMode.valueOf(it) }.getOrNull() } ?: RepeatMode.OFF,
            playbackSpeed = p[Keys.SPEED] ?: 1.0f,
            playbackPitch = p[Keys.PITCH] ?: 1.0f,
            volume = p[Keys.VOLUME] ?: 1.0f,
            lastTrackId = p[Keys.LAST_TRACK],
            lastPositionMs = p[Keys.LAST_POS] ?: 0L,
            downloadFormat = p[Keys.DOWNLOAD_FORMAT] ?: "M4A",
            maxCacheMb = p[Keys.MAX_CACHE_MB] ?: 1024,
            safFolderUris = p[Keys.SAF_FOLDERS] ?: emptySet(),
            eqState = EqState(
                enabled = p[Keys.EQ_ENABLED] ?: false,
                preampDb = p[Keys.EQ_PREAMP] ?: 0f,
                balance = p[Keys.EQ_BALANCE] ?: 0f,
                limiterEnabled = p[Keys.EQ_LIMITER] ?: true,
                reverbAmount = p[Keys.EQ_REVERB] ?: 0,
                crossfeedEnabled = p[Keys.EQ_CROSSFEED] ?: false,
                bandsDb = bands,
                activePreset = p[Keys.EQ_PRESET] ?: "Flat",
            ),
        )
    }

    suspend fun updateTheme(mode: ThemeMode? = null, presetId: String? = null, dynamicArt: Boolean? = null, accentHex: Long? = null) {
        context.tiyaDataStore.edit { p ->
            mode?.let { p[Keys.THEME_MODE] = it.name }
            presetId?.let { p[Keys.THEME_PRESET] = it }
            dynamicArt?.let { p[Keys.DYNAMIC_ART] = it }
            accentHex?.let { p[Keys.CUSTOM_ACCENT] = it }
        }
    }

    suspend fun updateVisuals(visualizer: Boolean? = null, vinyl: Boolean? = null) {
        context.tiyaDataStore.edit { p ->
            visualizer?.let { p[Keys.VISUALIZER] = it }
            vinyl?.let { p[Keys.VINYL_SKIN] = it }
        }
    }

    suspend fun updatePlayback(
        shuffle: Boolean? = null,
        repeat: RepeatMode? = null,
        speed: Float? = null,
        pitch: Float? = null,
        volume: Float? = null,
        gapless: Boolean? = null,
    ) {
        context.tiyaDataStore.edit { p ->
            shuffle?.let { p[Keys.SHUFFLE] = it }
            repeat?.let { p[Keys.REPEAT] = it.name }
            speed?.let { p[Keys.SPEED] = it }
            pitch?.let { p[Keys.PITCH] = it }
            volume?.let { p[Keys.VOLUME] = it }
            gapless?.let { p[Keys.GAPLESS] = it }
        }
    }

    suspend fun saveSession(trackId: String?, positionMs: Long) {
        context.tiyaDataStore.edit { p ->
            if (trackId != null) p[Keys.LAST_TRACK] = trackId else p.remove(Keys.LAST_TRACK)
            p[Keys.LAST_POS] = positionMs
        }
    }

    suspend fun updateEq(eq: EqState) {
        context.tiyaDataStore.edit { p ->
            p[Keys.EQ_ENABLED] = eq.enabled
            p[Keys.EQ_PREAMP] = eq.preampDb
            p[Keys.EQ_BALANCE] = eq.balance
            p[Keys.EQ_LIMITER] = eq.limiterEnabled
            p[Keys.EQ_REVERB] = eq.reverbAmount
            p[Keys.EQ_CROSSFEED] = eq.crossfeedEnabled
            p[Keys.EQ_BANDS] = eq.bandsDb.joinToString(",")
            p[Keys.EQ_PRESET] = eq.activePreset
        }
    }

    suspend fun addSafFolder(uri: String) {
        context.tiyaDataStore.edit { p ->
            p[Keys.SAF_FOLDERS] = (p[Keys.SAF_FOLDERS] ?: emptySet()) + uri
        }
    }

    suspend fun updateDownloads(format: String? = null, maxCacheMb: Int? = null) {
        context.tiyaDataStore.edit { p ->
            format?.let { p[Keys.DOWNLOAD_FORMAT] = it }
            maxCacheMb?.let { p[Keys.MAX_CACHE_MB] = it }
        }
    }
}
