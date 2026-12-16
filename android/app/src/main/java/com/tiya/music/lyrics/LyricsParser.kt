package com.tiya.music.lyrics

import com.tiya.music.domain.LyricsDocument
import com.tiya.music.domain.LyricsLine
import com.tiya.music.domain.LyricsSyncType
import com.tiya.music.domain.WordSpan

object LyricsParser {
    private val LRC_TAG = Regex("""\[(\d{1,3}):(\d{2})(?:\.(\d{1,3}))?]""")
    private val WORD_TAG = Regex("""<(\d{1,3}):(\d{2})(?:\.(\d{1,3}))?>""")
    private val YRC_LINE = Regex("""^\[(\d+),(\d+)](.*)$""")
    private val YRC_WORD = Regex("""\((\d+),(\d+),\d+\)([^()]+)""")
    private val QRC_WORD = Regex("""([^\[\]()]+)\((\d+),(\d+)\)""")

    fun parse(trackId: String, provider: String, raw: String, offsetMs: Long = 0L): LyricsDocument {
        val trimmed = raw.trim()
        if (trimmed.isEmpty()) {
            return LyricsDocument(trackId, provider, LyricsSyncType.NONE, emptyList(), offsetMs)
        }

        val yrcLines = parseYrc(trimmed)
        if (yrcLines.isNotEmpty()) {
            return LyricsDocument(trackId, provider, LyricsSyncType.WORD, yrcLines, offsetMs)
        }

        val lrcLines = parseLrc(trimmed)
        if (lrcLines.isNotEmpty()) {
            val hasWords = lrcLines.any { it.words.isNotEmpty() }
            return LyricsDocument(
                trackId,
                provider,
                if (hasWords) LyricsSyncType.WORD else LyricsSyncType.LINE,
                lrcLines,
                offsetMs,
            )
        }

        val plain = trimmed.lines()
            .map { it.trim() }
            .filter { it.isNotEmpty() }
            .map { LyricsLine(0L, 0L, it) }
        return LyricsDocument(trackId, provider, LyricsSyncType.NONE, plain, offsetMs)
    }

    private fun parseYrc(raw: String): List<LyricsLine> {
        val out = mutableListOf<LyricsLine>()
        for (line in raw.lines()) {
            val m = YRC_LINE.matchEntire(line.trim()) ?: continue
            val start = m.groupValues[1].toLongOrNull() ?: continue
            val dur = m.groupValues[2].toLongOrNull() ?: 0L
            val body = m.groupValues[3]
            val words = YRC_WORD.findAll(body).map { w ->
                val ws = w.groupValues[1].toLongOrNull() ?: start
                val wd = w.groupValues[2].toLongOrNull() ?: 0L
                WordSpan(ws, ws + wd, w.groupValues[3])
            }.toList()
            val text = if (words.isNotEmpty()) words.joinToString("") { it.text } else body
            out.add(LyricsLine(start, start + dur, text.trim(), words = words))
        }
        return out.sortedBy { it.startMs }
    }

    private fun parseLrc(raw: String): List<LyricsLine> {
        val timed = mutableListOf<LyricsLine>()
        for (rawLine in raw.lines()) {
            val line = rawLine.trim()
            val tags = LRC_TAG.findAll(line).toList()
            if (tags.isEmpty()) continue
            val content = line.replace(LRC_TAG, "").trim()
            if (content.isEmpty()) continue

            val words = parseEnhancedWords(content)
            val cleanText = if (words.isNotEmpty()) {
                words.joinToString("") { it.text }.trim()
            } else {
                content
            }

            for (tag in tags) {
                val startMs = toMillis(tag.groupValues[1], tag.groupValues[2], tag.groupValues[3])
                timed.add(LyricsLine(startMs, startMs + 4000L, cleanText, words = words))
            }
        }
        val sorted = timed.sortedBy { it.startMs }
        return sorted.mapIndexed { idx, item ->
            val nextStart = sorted.getOrNull(idx + 1)?.startMs ?: (item.startMs + 5000L)
            item.copy(endMs = nextStart.coerceAtLeast(item.startMs + 200L))
        }
    }

    private fun parseEnhancedWords(content: String): List<WordSpan> {
        val qrcMatches = QRC_WORD.findAll(content).toList()
        if (qrcMatches.isNotEmpty()) {
            return qrcMatches.map { m ->
                val ws = m.groupValues[2].toLongOrNull() ?: 0L
                val wd = m.groupValues[3].toLongOrNull() ?: 250L
                WordSpan(ws, ws + wd, m.groupValues[1])
            }
        }
        val matches = WORD_TAG.findAll(content).toList()
        if (matches.isEmpty()) return emptyList()
        val spans = mutableListOf<WordSpan>()
        for (i in matches.indices) {
            val cur = matches[i]
            val startMs = toMillis(cur.groupValues[1], cur.groupValues[2], cur.groupValues[3])
            val textStart = cur.range.last + 1
            val textEnd = matches.getOrNull(i + 1)?.range?.first ?: content.length
            val wordText = content.substring(textStart, textEnd)
            val endMs = matches.getOrNull(i + 1)?.let {
                toMillis(it.groupValues[1], it.groupValues[2], it.groupValues[3])
            } ?: (startMs + 400L)
            if (wordText.isNotEmpty()) {
                spans.add(WordSpan(startMs, endMs, wordText))
            }
        }
        return spans
    }

    private fun toMillis(minStr: String, secStr: String, fracStr: String): Long {
        val min = minStr.toLongOrNull() ?: 0L
        val sec = secStr.toLongOrNull() ?: 0L
        val fracMs = when (fracStr.length) {
            0 -> 0L
            1 -> (fracStr.toLongOrNull() ?: 0L) * 100L
            2 -> (fracStr.toLongOrNull() ?: 0L) * 10L
            else -> fracStr.take(3).toLongOrNull() ?: 0L
        }
        return min * 60_000L + sec * 1000L + fracMs
    }

    fun activeLineIndex(doc: LyricsDocument, positionMs: Long): Int {
        if (doc.lines.isEmpty() || doc.syncType == LyricsSyncType.NONE) return -1
        val adjusted = positionMs + doc.offsetMs
        var lo = 0
        var hi = doc.lines.lastIndex
        var ans = -1
        while (lo <= hi) {
            val mid = (lo + hi) ushr 1
            if (doc.lines[mid].startMs <= adjusted) {
                ans = mid
                lo = mid + 1
            } else {
                hi = mid - 1
            }
        }
        return ans
    }
}
