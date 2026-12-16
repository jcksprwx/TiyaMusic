package com.tiya.music.core

import org.junit.Assert.assertEquals
import org.junit.Test

class FormattersTest {
    @Test
    fun formatsDurationsCorrectly() {
        assertEquals("0:00", Formatters.duration(0L))
        assertEquals("0:00", Formatters.duration(-500L))
        assertEquals("3:05", Formatters.duration(185_000L))
        assertEquals("1:02:03", Formatters.duration(3_723_000L))
    }

    @Test
    fun formatsSampleRatesCorrectly() {
        assertEquals("—", Formatters.sampleRateKhz(0))
        assertEquals("44.1 kHz", Formatters.sampleRateKhz(44100))
        assertEquals("48 kHz", Formatters.sampleRateKhz(48000))
        assertEquals("96 kHz", Formatters.sampleRateKhz(96000))
        assertEquals("192 kHz", Formatters.sampleRateKhz(192000))
    }

    @Test
    fun formatsFileSizesCorrectly() {
        assertEquals("0 B", Formatters.fileSize(0L))
        assertEquals("512 KB", Formatters.fileSize(512L * 1024L))
        assertEquals("24.5 MB", Formatters.fileSize((24.5 * 1024 * 1024).toLong()))
    }
}
