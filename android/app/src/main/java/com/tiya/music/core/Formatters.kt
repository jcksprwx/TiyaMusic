package com.tiya.music.core

import java.util.Locale
import kotlin.math.abs
import kotlin.math.roundToInt

object Formatters {
    fun duration(ms: Long): String {
        val totalSecs = (ms / 1000L).coerceAtLeast(0L)
        val hours = totalSecs / 3600L
        val mins = (totalSecs % 3600L) / 60L
        val secs = totalSecs % 60L
        return if (hours > 0) {
            String.format(Locale.US, "%d:%02d:%02d", hours, mins, secs)
        } else {
            String.format(Locale.US, "%d:%02d", mins, secs)
        }
    }

    fun sampleRateKhz(hz: Int): String {
        if (hz <= 0) return "—"
        val khz = hz / 1000f
        return if (abs(khz - khz.roundToInt()) < 0.05f) {
            "${khz.roundToInt()} kHz"
        } else {
            String.format(Locale.US, "%.1f kHz", khz)
        }
    }

    fun fileSize(bytes: Long): String {
        if (bytes <= 0L) return "0 B"
        val mb = bytes / (1024.0 * 1024.0)
        return if (mb >= 1.0) {
            String.format(Locale.US, "%.1f MB", mb)
        } else {
            String.format(Locale.US, "%.0f KB", bytes / 1024.0)
        }
    }
}
