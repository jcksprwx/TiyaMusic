package com.tiya.music.core

import android.content.Context
import android.content.SharedPreferences
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey
import dagger.hilt.android.qualifiers.ApplicationContext
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class SecureVault @Inject constructor(
    @ApplicationContext private val context: Context,
) {
    private val prefs: SharedPreferences by lazy {
        val masterKey = MasterKey.Builder(context)
            .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
            .build()
        EncryptedSharedPreferences.create(
            context,
            "tiyamusic_secure_vault",
            masterKey,
            EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
            EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
        )
    }

    fun getSecret(key: String): String? = prefs.getString(key, null)

    fun setSecret(key: String, value: String) {
        prefs.edit().putString(key, value).apply()
    }

    fun deleteSecret(key: String) {
        prefs.edit().remove(key).apply()
    }

    companion object {
        const val KEY_YTM_COOKIE = "ytm_cookie"
        const val KEY_SPOTIFY_SP_DC = "spotify_sp_dc"
        const val KEY_LISTENBRAINZ_TOKEN = "listenbrainz_token"
    }
}
