package com.tiya.music.lyrics

import com.tiya.music.domain.LyricsSyncType
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class LyricsParserTest {
    @Test
    fun parsesStandardLrcAndFindsActiveLineWithOffset() {
        val lrc = """
            [00:05.00]First line
            [00:10.50]Second line
            [00:20.00]Third line
        """.trimIndent()

        val doc = LyricsParser.parse("t1", "LRCLIB", lrc, offsetMs = 500L)
        assertEquals(LyricsSyncType.LINE, doc.syncType)
        assertEquals(3, doc.lines.size)
        assertEquals("First line", doc.lines[0].text)
        assertEquals(5000L, doc.lines[0].startMs)
        assertEquals(10500L, doc.lines[0].endMs)

        // At 4600ms + 500ms offset = 5100ms -> line 0
        assertEquals(0, LyricsParser.activeLineIndex(doc, 4600L))
        // At 10100ms + 500ms offset = 10600ms -> line 1
        assertEquals(1, LyricsParser.activeLineIndex(doc, 10100L))
        // Before first line
        assertEquals(-1, LyricsParser.activeLineIndex(doc, 1000L))
    }

    @Test
    fun parsesEnhancedWordSyncedLrc() {
        val enhanced = "[00:12.00]<00:12.00>Hello <00:12.50>Tiya <00:13.00>World"
        val doc = LyricsParser.parse("t2", "LRCLIB", enhanced)
        assertEquals(LyricsSyncType.WORD, doc.syncType)
        assertEquals(1, doc.lines.size)
        assertEquals(3, doc.lines[0].words.size)
        assertEquals("Hello ", doc.lines[0].words[0].text)
        assertEquals(12000L, doc.lines[0].words[0].startMs)
        assertEquals(12500L, doc.lines[0].words[0].endMs)
    }

    @Test
    fun parsesNetEaseYrcFormat() {
        val yrc = "[1000,3000](1000,500,0)Good (1500,1000,0)morning"
        val doc = LyricsParser.parse("t3", "YRC", yrc)
        assertEquals(LyricsSyncType.WORD, doc.syncType)
        assertEquals(1, doc.lines.size)
        assertEquals("Good morning", doc.lines[0].text)
        assertEquals(2, doc.lines[0].words.size)
        assertEquals(1500L, doc.lines[0].words[1].startMs)
        assertEquals(2500L, doc.lines[0].words[1].endMs)
    }

    @Test
    fun fallsBackToPlainLyricsWhenUntimed() {
        val plain = "Line one\nLine two\n"
        val doc = LyricsParser.parse("t4", "Embedded", plain)
        assertEquals(LyricsSyncType.NONE, doc.syncType)
        assertEquals(2, doc.lines.size)
        assertEquals(-1, LyricsParser.activeLineIndex(doc, 5000L))
        assertTrue(doc.lines[0].words.isEmpty())
    }
}
