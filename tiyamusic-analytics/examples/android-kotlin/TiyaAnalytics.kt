package com.tiyamusic.analytics

import kotlinx.coroutines.*
import okhttp3.*
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONObject
import java.util.UUID
import java.util.concurrent.TimeUnit

/**
 * Non-blocking anonymous analytics client for TiyaMusic Android.
 * Uses OkHttp + Coroutines; never blocks playback or UI on network errors.
 */
class TiyaAnalytics(
    apiBaseUrl: String,
    private val appVersion: String,
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
) {
    private val baseUrl = apiBaseUrl.trimEnd('/')
    private val sessionId = UUID.randomUUID().toString()
    private val jsonMedia = "application/json; charset=utf-8".toMediaType()
    private val client = OkHttpClient.Builder()
        .connectTimeout(5, TimeUnit.SECONDS)
        .readTimeout(5, TimeUnit.SECONDS)
        .writeTimeout(5, TimeUnit.SECONDS)
        .build()

    private var heartbeatJob: Job? = null

    fun start() {
        if (heartbeatJob?.isActive == true) return
        heartbeatJob = scope.launch {
            registerWithBackoff()
            while (isActive) {
                delay(30_000L)
                sendHeartbeat()
            }
        }
    }

    fun trackEvent(eventType: String) {
        scope.launch {
            val payload = JSONObject()
                .put("sessionId", sessionId)
                .put("eventType", eventType)
                .put("platform", "android")
                .put("appVersion", appVersion)
            postJson("/api/v1/events", payload)
        }
    }

    fun stop() {
        heartbeatJob?.cancel()
        heartbeatJob = null
        scope.launch {
            val payload = JSONObject().put("sessionId", sessionId)
            postJson("/api/v1/session/end", payload)
        }
    }

    private suspend fun registerWithBackoff() {
        val payload = JSONObject()
            .put("sessionId", sessionId)
            .put("platform", "android")
            .put("appVersion", appVersion)
        repeat(3) { attempt ->
            if (postJson("/api/v1/session/register", payload)) return
            delay(500L * (1 shl attempt))
        }
    }

    private fun sendHeartbeat() {
        val payload = JSONObject()
            .put("sessionId", sessionId)
            .put("platform", "android")
            .put("appVersion", appVersion)
        postJson("/api/v1/session/heartbeat", payload)
    }

    private fun postJson(path: String, json: JSONObject): Boolean {
        return try {
            val req = Request.Builder()
                .url("$baseUrl$path")
                .post(json.toString().toRequestBody(jsonMedia))
                .build()
            client.newCall(req).execute().use { it.isSuccessful }
        } catch (_: Exception) {
            false
        }
    }
}
