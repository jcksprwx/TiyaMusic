# TiyaMusic Android — Architecture

## 1. Module & Package Layout

```
android/
├── app/                              # Android Application module (Kotlin + Compose + Hilt)
│   └── src/main/java/com/tiya/music/
│       ├── MainActivity.kt           # Single-activity host with adaptive window size classes
│       ├── TiyaMusicApp.kt           # @HiltAndroidApp + NotificationChannels + Analytics init
│       ├── core/                     # Result wrappers, Dispatchers, Formatters, Security (Keystore)
│       ├── domain/                   # Pure Kotlin domain models & repository interfaces
│       ├── data/
│       │   ├── db/                   # Room Database, Entities, DAOs, Migrations
│       │   ├── datastore/            # DataStore Preferences (Settings, EQ, Theme, Playback state)
│       │   ├── remote/               # YouTube Music InnerTube, LRCLib, Spotify Transfer, Analytics
│       │   └── repository/           # Repository implementations
│       ├── di/                       # Hilt Modules (Database, Network, Audio, Repository)
│       ├── navigation/               # Compose Navigation routes & adaptive scaffold
│       ├── playback/                 # Media3 MediaSessionService, AudioFocus, DeviceMonitor, SleepTimer
│       ├── audio/                    # Kotlin AudioEngine bridge, JNI wrapper, Equalizer, Diagnostics
│       ├── lyrics/                   # LRC / YRC / QRC / KRC parser & sync engine
│       ├── library/                  # MediaStore + SAF recursive scanner
│       ├── downloads/                # WorkManager DownloadWorker, LRU cache manager
│       └── ui/
│           ├── theme/                # Material 3 + 30 Theme Presets + Dynamic Cover Palette
│           ├── components/           # MiniPlayer, TrackRow, Artwork, Visualizer, AudioFormatSheet
│           └── screens/              # Home, Library, Search, Playlists, PlaylistDetail, NowPlaying, Equalizer, Lyrics, Settings
└── audio-engine/                     # Standalone Rust crate for Android JNI DSP (no desktop Cargo coupling)
    ├── Cargo.toml
    └── src/lib.rs                    # 10-band Biquad EQ, Limiter, Stereo Crossfeed/Balance, JNI exports
```

## 2. Clean Architecture & Data Flow

1. **UI Layer (Jetpack Compose + StateFlow ViewModels)**:
   - Unidirectional Data Flow (`UiState` + `UiEvent`).
   - Adaptive `NavigationBar` on compact phones, `NavigationRail` / `PermanentNavigationDrawer` on tablets & foldables.
   - Persistent `MiniPlayer` docked above bottom navigation.
2. **Domain Layer**:
   - Framework-free Kotlin models (`Track`, `AudioSpecs`, `AudioPipelineState`, `Playlist`, `LyricsDocument`, `EqPreset`, `ThemePreset`) and repository interfaces.
3. **Data Layer**:
   - **Room** (`TiyaDatabase`) with explicit `Migration` objects for every schema increment.
   - **DataStore** (`PreferencesDataStore`) for theme, EQ gains, playback speed/pitch, repeat/shuffle, download settings, and sleep timer defaults.
   - **Android Keystore (`EncryptedSharedPreferences`)** for YouTube Music cookies, Spotify `sp_dc`, and self-hosted server credentials.
4. **Playback & Audio Pipeline**:
   - `TiyaPlaybackService` extends `MediaSessionService` and owns the Media3 `ExoPlayer` + `AudioSession` + `AudioDeviceCallback` (Bluetooth / USB DAC detection).
   - `AudioDiagnosticsMonitor` queries `AudioManager.getDevices(GET_DEVICES_OUTPUTS)` and active stream format to report real sample rate, channel count, bit depth/encoding, device name, and whether resampling occurs (never claiming bit-perfect unless verified on a direct USB/hardware path).
   - `audio-engine` (Rust JNI) provides the exact 10-band biquad EQ (`31.25 Hz` – `16 kHz`, `Q = 1.0`) and limiter math ported from `src/audio/eq.rs`.
