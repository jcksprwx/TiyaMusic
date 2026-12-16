package com.tiya.music.data.repository

import com.tiya.music.domain.Track
import com.tiya.music.domain.TrackSource
import org.junit.Assert.assertEquals
import org.junit.Test

class PlaylistCsvExportTest {
    @Test
    fun escapesQuotesAndFormatsCsvRows() {
        val tracks = listOf(
            Track(
                id = "1",
                title = "Hello \"Tiya\"",
                artist = "Artist, One",
                album = "Album A",
                durationMs = 215000L,
                audioUri = "content://media/1",
                source = TrackSource.LOCAL,
            ),
        )
        val csv = MusicRepository.formatPlaylistCsv(tracks)
        val expected = "Title,Artist,Album,DurationMs\n\"Hello \"\"Tiya\"\"\",\"Artist, One\",\"Album A\",215000\n"
        assertEquals(expected, csv)
    }
}
