package com.tiya.music.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import com.tiya.music.domain.ThemeMode
import com.tiya.music.domain.ThemePreset

object TiyaThemeCatalog {
    val PRESETS: List<ThemePreset> = listOf(
        ThemePreset("tiyamusic", "TiyaMusic", 0xFFFB7185L, 0xFF141112L),
        ThemePreset("classic", "Classic", 0xFFFF4D4DL, 0xFF121212L),
        ThemePreset("apple-music", "Apple Music", 0xFFFA243CL, 0xFF111113L),
        ThemePreset("apple-music-v3", "Apple Music v3", 0xFFFF375FL, 0xFF0E0E10L),
        ThemePreset("burn", "Burn", 0xFFFF6B35L, 0xFF18100DL),
        ThemePreset("clarity-theme", "Clarity", 0xFF38BDF8L, 0xFF0F172AL),
        ThemePreset("colorful-vocals", "Colorful Vocals", 0xFFA855F7L, 0xFF15101EL),
        ThemePreset("darky", "Darky", 0xFF94A3B8L, 0xFF09090BL),
        ThemePreset("dynamic-background", "Dynamic", 0xFFEC4899L, 0xFF161117L),
        ThemePreset("expressive", "Expressive", 0xFF34D399L, 0xFF0D1714L),
        ThemePreset("fluent", "Fluent", 0xFF60A5FAL, 0xFF14161BL),
        ThemePreset("glassy-blur", "Glassy Blur", 0xFFF472B6L, 0xFF18141CL),
        ThemePreset("lucid", "Lucid", 0xFF818CF8L, 0xFF11121CL),
        ThemePreset("lyric-glow", "Lyric Glow", 0xFFFBBF24L, 0xFF17130EL),
        ThemePreset("material3", "Material 3", 0xFFD0BCFFL, 0xFF141218L),
        ThemePreset("minimal", "Minimal", 0xFFE2E8F0L, 0xFF101012L),
        ThemePreset("modern-player", "Modern Player", 0xFF2DD4BFL, 0xFF0E1716L),
        ThemePreset("spicy-for-ytm", "Spicy", 0xFFF97316L, 0xFF19110CL),
        ThemePreset("spinning-record", "Spinning Record", 0xFFF43F5EL, 0xFF140E10L),
        ThemePreset("spotlight", "Spotlight", 0xFFFACC15L, 0xFF16140DL),
        ThemePreset("sustain", "Sustain", 0xFF4ADE80L, 0xFF0E1610L),
    )

    fun find(id: String): ThemePreset = PRESETS.firstOrNull { it.id == id } ?: PRESETS.first()
}

@Composable
fun TiyaMusicTheme(
    themeMode: ThemeMode,
    presetId: String,
    dynamicArtworkColors: Boolean,
    artworkAccent: Color?,
    customAccentHex: Long,
    content: @Composable () -> Unit,
) {
    val preset = TiyaThemeCatalog.find(presetId)
    val dark = when (themeMode) {
        ThemeMode.DARK -> true
        ThemeMode.LIGHT -> false
        ThemeMode.SYSTEM -> isSystemInDarkTheme()
    }
    val accent = if (dynamicArtworkColors && artworkAccent != null) {
        artworkAccent
    } else if (presetId == "custom") {
        Color(customAccentHex)
    } else {
        Color(preset.accentHex)
    }
    val bg = if (dark) Color(preset.surfaceHex) else Color(0xFFF8F7F9)

    val scheme = if (dark) {
        darkColorScheme(
            primary = accent,
            secondary = accent.copy(alpha = 0.78f),
            background = bg,
            surface = bg,
            surfaceVariant = Color(0xFF221D1F),
            onPrimary = Color(0xFF140D0E),
            onBackground = Color(0xFFF6F2F4),
            onSurface = Color(0xFFF6F2F4),
            onSurfaceVariant = Color(0xFFB6ABB0),
        )
    } else {
        lightColorScheme(
            primary = accent,
            secondary = accent.copy(alpha = 0.8f),
            background = bg,
            surface = bg,
            surfaceVariant = Color(0xFFECE8EE),
            onPrimary = Color.White,
            onBackground = Color(0xFF161215),
            onSurface = Color(0xFF161215),
            onSurfaceVariant = Color(0xFF5D5358),
        )
    }

    MaterialTheme(
        colorScheme = scheme,
        content = content,
    )
}
