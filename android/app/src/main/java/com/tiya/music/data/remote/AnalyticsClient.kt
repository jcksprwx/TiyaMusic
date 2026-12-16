package com.tiya.music.data.remote

import com.tiya.music.BuildConfig
import com.tiya.music.domain.AnalyticsOverview
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.security.SecureRandom
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class AnalyticsClient @Inject constructor(
    private val http: OkHttpClient,
) {
    private val json = Json { ignoreUnknownKeys = true }
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val sessionId: String = generateSessionId()

    private val _overview = MutableStateFlow(AnalyticsOverview())
    val overview: StateFlow<AnalyticsOverview> = _overview.asStateFlow()

    @Volatile
    private var started = false

    fun start() {
        if (started) return
        started = true
        scope.launch {
            registerAndPing("app_open")
            while (isActive) {
                delay(30_000L)
                heartbeat()
                refreshStats()
            }
        }
    }

    fun trackEvent(eventType: String) {
        scope.launch {
            postJson(
                "$API_BASE/api/v1/events",
                json.encodeToString(
                    EventPayload(
                        sessionId = sessionId,
                        eventType = eventType,
                        platform = "android",
                        appVersion = BuildConfig.VERSION_NAME,
                    ),
                ),
            )
        }
    }

    fun shutdown() {
        scope.launch {
            postJson(
                "$API_BASE/api/v1/session/end",
                json.encodeToString(SessionOnlyPayload(sessionId)),
            )
        }
    }

    private fun registerAndPing(initialEvent: String) {
        postJson(
            "$API_BASE/api/v1/session/register",
            json.encodeToString(
                RegisterPayload(
                    sessionId = sessionId,
                    platform = "android",
                    appVersion = BuildConfig.VERSION_NAME,
                ),
            ),
        )
        postJson(
            "$API_BASE/api/v1/events",
            json.encodeToString(
                EventPayload(
                    sessionId = sessionId,
                    eventType = initialEvent,
                    platform = "android",
                    appVersion = BuildConfig.VERSION_NAME,
                ),
            ),
        )
        refreshStats()
    }

    private fun heartbeat() {
        postJson(
            "$API_BASE/api/v1/session/heartbeat",
            json.encodeToString(SessionOnlyPayload(sessionId)),
        )
    }

    fun refreshStats() {
        runCatching {
            val liveReq = Request.Builder().url("$API_BASE/api/stats/live").get().build()
            val ovReq = Request.Builder().url("$API_BASE/api/stats/overview").get().build()
            val live = http.newCall(liveReq).execute().use { resp ->
                if (!resp.isSuccessful) return@use null
                resp.body?.string()?.let { json.decodeFromString<LiveStatsDto>(it) }
            }
            val ov = http.newCall(ovReq).execute().use { resp ->
                if (!resp.isSuccessful) return@use null
                resp.body?.string()?.let { json.decodeFromString<OverviewStatsDto>(it) }
            }
            if (live != null) {
                _overview.value = AnalyticsOverview(
                    onlineTotal = live.online,
                    windowsOnline = live.windows,
                    androidOnline = live.android,
                    webOnline = live.web,
                    totalSessions = ov?.totalSessions ?: _overview.value.totalSessions,
                )
            }
        }
    }

    private fun postJson(url: String, body: String) {
        runCatching {
            val req = Request.Builder()
                .url(url)
                .post(body.toRequestBody("application/json".toMediaType()))
                .build()
            http.newCall(req).execute().close()
        }
    }

    private fun generateSessionId(): String {
        val bytes = ByteArray(16)
        SecureRandom().nextBytes(bytes)
        return bytes.joinToString("") { "%02x".format(it) }
    }

    @Serializable
    private data class RegisterPayload(
        val sessionId: String,
        val platform: String,
        val appVersion: String,
    )

    @Serializable
    private data class SessionOnlyPayload(val sessionId: String)

    @Serializable
    private data class EventPayload(
        val sessionId: String,
        val eventType: String,
        val platform: String,
        val appVersion: String,
    )

    @Serializable
    private data class LiveStatsDto(
        val online: Int = 0,
        val windows: Int = 0,
        val android: Int = 0,
        val web: Int = 0,
    )

    @Serializable
    private data class OverviewStatsDto(
        val totalSessions: Long = 0,
    )

    companion object {
        private const val API_BASE = "https://tiyamusic-api.tiya.workers.dev"
    }
}
