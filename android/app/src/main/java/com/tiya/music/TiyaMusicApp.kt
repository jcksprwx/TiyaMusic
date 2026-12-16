package com.tiya.music

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.os.Build
import com.tiya.music.data.remote.AnalyticsClient
import dagger.hilt.android.HiltAndroidApp
import javax.inject.Inject

@HiltAndroidApp
class TiyaMusicApp : Application() {
    @Inject
    lateinit var analyticsClient: AnalyticsClient

    override fun onCreate() {
        super.onCreate()
        createNotificationChannels()
        analyticsClient.start()
    }

    private fun createNotificationChannels() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val nm = getSystemService(NotificationManager::class.java)
            nm.createNotificationChannel(
                NotificationChannel(
                    "tiya_playback",
                    getString(R.string.playback_channel_name),
                    NotificationManager.IMPORTANCE_LOW,
                ),
            )
            nm.createNotificationChannel(
                NotificationChannel(
                    "tiya_downloads",
                    getString(R.string.download_channel_name),
                    NotificationManager.IMPORTANCE_LOW,
                ),
            )
        }
    }
}
