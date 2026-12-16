package com.tiya.music.di

import android.content.Context
import androidx.room.Room
import com.tiya.music.data.db.DownloadDao
import com.tiya.music.data.db.LyricsDao
import com.tiya.music.data.db.PlaylistDao
import com.tiya.music.data.db.QueueDao
import com.tiya.music.data.db.TiyaDatabase
import com.tiya.music.data.db.TrackDao
import dagger.Module
import dagger.Provides
import dagger.hilt.InstallIn
import dagger.hilt.android.qualifiers.ApplicationContext
import dagger.hilt.components.SingletonComponent
import okhttp3.OkHttpClient
import java.util.concurrent.TimeUnit
import javax.inject.Singleton

@Module
@InstallIn(SingletonComponent::class)
object AppModule {

    @Provides
    @Singleton
    fun provideDatabase(@ApplicationContext context: Context): TiyaDatabase {
        return Room.databaseBuilder(context, TiyaDatabase::class.java, "tiyamusic.db")
            .addMigrations(TiyaDatabase.MIGRATION_1_2)
            .build()
    }

    @Provides fun provideTrackDao(db: TiyaDatabase): TrackDao = db.trackDao()
    @Provides fun providePlaylistDao(db: TiyaDatabase): PlaylistDao = db.playlistDao()
    @Provides fun provideQueueDao(db: TiyaDatabase): QueueDao = db.queueDao()
    @Provides fun provideLyricsDao(db: TiyaDatabase): LyricsDao = db.lyricsDao()
    @Provides fun provideDownloadDao(db: TiyaDatabase): DownloadDao = db.downloadDao()

    @Provides
    @Singleton
    fun provideOkHttp(): OkHttpClient {
        return OkHttpClient.Builder()
            .connectTimeout(15, TimeUnit.SECONDS)
            .readTimeout(25, TimeUnit.SECONDS)
            .build()
    }
}
