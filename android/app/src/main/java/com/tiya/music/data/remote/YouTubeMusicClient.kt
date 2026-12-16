package com.tiya.music.data.remote

import com.tiya.music.core.SecureVault
import com.tiya.music.domain.Track
import com.tiya.music.domain.TrackSource
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.net.URLEncoder
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class YouTubeMusicClient @Inject constructor(
    private val http: OkHttpClient,
    private val vault: SecureVault,
) {
    private val json = Json { ignoreUnknownKeys = true }

    fun isSignedIn(): Boolean = !vault.getSecret(SecureVault.KEY_YTM_COOKIE).isNullOrBlank()

    fun saveCookie(cookie: String) {
        vault.setSecret(SecureVault.KEY_YTM_COOKIE, cookie.trim())
    }

    fun signOut() {
        vault.deleteSecret(SecureVault.KEY_YTM_COOKIE)
    }

    suspend fun searchTracks(query: String): List<Track> = withContext(Dispatchers.IO) {
        if (query.isBlank()) return@withContext emptyList()
        val payload = """
            {
              "context": {
                "client": {
                  "clientName": "WEB_REMIX",
                  "clientVersion": "1.20241127.01.00"
                }
              },
              "query": ${json.encodeToString(kotlinx.serialization.serializer(), query)}
            }
        """.trimIndent()

        val reqBuilder = Request.Builder()
            .url("https://music.youtube.com/youtubei/v1/search?prettyPrint=false")
            .header("User-Agent", "Mozilla/5.0")
            .header("Origin", "https://music.youtube.com")
            .post(payload.toRequestBody("application/json".toMediaType()))

        vault.getSecret(SecureVault.KEY_YTM_COOKIE)?.let { cookie ->
            if (cookie.isNotBlank()) reqBuilder.header("Cookie", cookie)
        }

        val raw = runCatching {
            http.newCall(reqBuilder.build()).execute().use { resp ->
                if (!resp.isSuccessful) null else resp.body?.string()
            }
        }.getOrNull() ?: return@withContext emptyList()

        parseSearchResponse(raw)
    }

    suspend fun fetchLrclibLyrics(title: String, artist: String, durationSec: Int): String? =
        withContext(Dispatchers.IO) {
            val t = URLEncoder.encode(title, "UTF-8")
            val a = URLEncoder.encode(artist, "UTF-8")
            val url = "https://lrclib.net/api/get?track_name=$t&artist_name=$a&duration=$durationSec"
            val req = Request.Builder().url(url).header("User-Agent", "TiyaMusic Android/1.3.4").get().build()
            runCatching {
                http.newCall(req).execute().use { resp ->
                    if (!resp.isSuccessful) return@use null
                    val body = resp.body?.string() ?: return@use null
                    val obj = json.parseToJsonElement(body).jsonObject
                    obj["syncedLyrics"]?.jsonPrimitive?.contentOrNull
                        ?: obj["plainLyrics"]?.jsonPrimitive?.contentOrNull
                }
            }.getOrNull()
        }

    internal fun parseSearchResponse(raw: String): List<Track> = Companion.parseSearchResponse(raw, json)

    companion object {
        private val defaultJson = Json { ignoreUnknownKeys = true }

        internal fun parseSearchResponse(raw: String, json: Json = defaultJson): List<Track> {
            val root = runCatching { json.parseToJsonElement(raw).jsonObject }.getOrNull() ?: return emptyList()
            val tracks = mutableListOf<Track>()
            collectMusicResponsiveItems(root, tracks)
            return tracks.distinctBy { it.id }
        }

        private fun collectMusicResponsiveItems(node: Any, out: MutableList<Track>) {
            when (node) {
                is JsonObject -> {
                    val renderer = node["musicResponsiveListItemRenderer"]?.jsonObject
                    if (renderer != null) {
                        parseRenderer(renderer)?.let { out.add(it) }
                    }
                    node.values.forEach { collectMusicResponsiveItems(it, out) }
                }
                is JsonArray -> node.forEach { collectMusicResponsiveItems(it, out) }
            }
        }

        private fun parseRenderer(r: JsonObject): Track? {
            val videoId = r["playlistItemData"]?.jsonObject?.get("videoId")?.jsonPrimitive?.contentOrNull
                ?: return null
            val flex = r["flexColumns"]?.jsonArray ?: return null
            val title = flex.getOrNull(0)?.jsonObject
                ?.get("musicResponsiveListItemFlexColumnRenderer")?.jsonObject
                ?.get("text")?.jsonObject?.get("runs")?.jsonArray
                ?.firstOrNull()?.jsonObject?.get("text")?.jsonPrimitive?.contentOrNull
                ?: return null

            val subtitleRuns = flex.getOrNull(1)?.jsonObject
                ?.get("musicResponsiveListItemFlexColumnRenderer")?.jsonObject
                ?.get("text")?.jsonObject?.get("runs")?.jsonArray
                ?.mapNotNull { it.jsonObject["text"]?.jsonPrimitive?.contentOrNull }
                ?: emptyList()

            val artist = subtitleRuns.firstOrNull { it != " • " && it != "Song" && it != "Video" } ?: "Unknown Artist"
            val thumb = r["thumbnail"]?.jsonObject
                ?.get("musicThumbnailRenderer")?.jsonObject
                ?.get("thumbnail")?.jsonObject
                ?.get("thumbnails")?.jsonArray
                ?.lastOrNull()?.jsonObject?.get("url")?.jsonPrimitive?.contentOrNull

            return Track(
                id = "ytm:$videoId",
                title = title,
                artist = artist,
                album = "",
                artworkUri = thumb,
                audioUri = "https://music.youtube.com/watch?v=$videoId",
                source = TrackSource.YOUTUBE_MUSIC,
            )
        }
    }
}
