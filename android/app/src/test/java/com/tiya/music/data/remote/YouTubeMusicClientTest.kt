package com.tiya.music.data.remote

import com.tiya.music.domain.TrackSource
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class YouTubeMusicClientTest {
    @Test
    fun parsesInnertubeMusicResponsiveListItemsAndDeduplicates() {
        val payload = """
            {
              "contents": {
                "tabbedSearchResultsRenderer": {
                  "tabs": [{
                    "tabRenderer": {
                      "content": {
                        "sectionListRenderer": {
                          "contents": [{
                            "musicShelfRenderer": {
                              "contents": [
                                {
                                  "musicResponsiveListItemRenderer": {
                                    "playlistItemData": { "videoId": "abc123" },
                                    "flexColumns": [
                                      {
                                        "musicResponsiveListItemFlexColumnRenderer": {
                                          "text": { "runs": [{ "text": "Midnight City" }] }
                                        }
                                      },
                                      {
                                        "musicResponsiveListItemFlexColumnRenderer": {
                                          "text": { "runs": [{ "text": "Song" }, { "text": " • " }, { "text": "M83" }] }
                                        }
                                      }
                                    ],
                                    "thumbnail": {
                                      "musicThumbnailRenderer": {
                                        "thumbnail": {
                                          "thumbnails": [
                                            { "url": "https://example.com/small.jpg" },
                                            { "url": "https://example.com/large.jpg" }
                                          ]
                                        }
                                      }
                                    }
                                  }
                                },
                                {
                                  "musicResponsiveListItemRenderer": {
                                    "playlistItemData": { "videoId": "abc123" },
                                    "flexColumns": [
                                      {
                                        "musicResponsiveListItemFlexColumnRenderer": {
                                          "text": { "runs": [{ "text": "Midnight City" }] }
                                        }
                                      }
                                    ]
                                  }
                                }
                              ]
                            }
                          }]
                        }
                      }
                    }
                  }]
                }
              }
            }
        """.trimIndent()

        val tracks = YouTubeMusicClient.parseSearchResponse(payload)
        assertEquals(1, tracks.size)
        assertEquals("ytm:abc123", tracks[0].id)
        assertEquals("Midnight City", tracks[0].title)
        assertEquals("M83", tracks[0].artist)
        assertEquals("https://example.com/large.jpg", tracks[0].artworkUri)
        assertEquals(TrackSource.YOUTUBE_MUSIC, tracks[0].source)
    }

    @Test
    fun returnsEmptyListOnMalformedJson() {
        assertTrue(YouTubeMusicClient.parseSearchResponse("{bad json").isEmpty())
    }
}
