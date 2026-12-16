# TiyaMusic Android — Porting Plan

## 1. Executive Summary
TiyaMusic Desktop is a native Rust application (`eframe`/`egui` + `rodio`/`cpal`/`symphonia` + `tokio`/`reqwest`), licensed under **GPL-3.0-only**, with **no Tauri/Electron layer**.  
This plan defines the phased, zero-desktop-impact port of TiyaMusic into `/android` using:
- **Kotlin + Jetpack Compose + Material 3** (adaptive phone/tablet/foldable UI)
- **Media3 `MediaSessionService` + Foreground Service** for background, lock-screen, Bluetooth, and notification playback
- **Custom Rust JNI Audio/DSP Engine (`android/audio-engine`)** + **Android `AudioTrack` / `AAudio` (`Oboe`)** for 10-band biquad EQ, reverb, crossfeed, limiter, FFT spectrum, and lossless/high-res diagnostics
- **Room + DataStore + Android Keystore (`EncryptedSharedPreferences`)** for local library, playlists, queue, lyrics cache, downloads, and credentials

---

## 2. Desktop Repository Analysis & Rust Module Classification

| Desktop Module(s) | Responsibility | Android Classification | Android Strategy |
| :--- | :--- | :--- | :--- |
| `src/audio/eq.rs`, `limiter.rs`, `reverb.rs`, `stereo.rs`, `spectrum.rs`, `tempo.rs` | 10-band biquad EQ, lookahead limiter, Schroeder reverb, crossfeed/mono/balance, 32-band FFT | **C (JNI/FFI)** + **D (Media3/AudioTrack)** | Port pure-Rust biquad/DSP math into `android/audio-engine` (CDylib via JNI) + expose Kotlin `AudioDspProcessor` fallback for pure-JVM unit tests. |
| `src/stream.rs`, `src/hls.rs`, `src/opus.rs`, `src/m4a.rs` | Range streaming, HLS TS/AAC, WebM-Opus to Ogg, M4A muxing | **B / D** | Media3 `ExoPlayer` / `DefaultHttpDataSource` handles HTTP range + HLS + DASH natively; Symphonia/MediaCodec handle FLAC, ALAC, OPUS, AAC, MP3, WAV, OGG, M4A/M4B. |
| `src/ytm.rs`, `src/ytmapi.rs`, `src/innertube.rs`, `src/login.rs` | YouTube Music InnerTube browse, search, library, playlists, auth | **D (Native Kotlin)** | Clean Ktor/OkHttp + kotlinx.serialization InnerTube client with Android Keystore cookie persistence & WebView/cookie sign-in. |
| `src/lyrics.rs`, `src/lyrics_cache.rs`, `src/translate.rs`, `src/bidi.rs` | Timed/word-synced lyrics (LRCLib, Better Lyrics, NetEase, QQ/Unison, LRC/TXT), translation, RTL | **A / D (Kotlin)** | Pure-Kotlin LRC/ELRC/YRC/QRC/KRC parser + Room `lyrics_cache` + LRCLib/NetEase/embedded tag reader. |
| `src/downloads.rs`, `src/convert.rs` | Offline downloads (M4A, MP3, OPUS, FLAC, WAV), FileOrganization, metadata tagging | **D (Native Android)** | WorkManager + Foreground `DownloadService` + SAF/MediaStore scoped storage + `jaudiotagger`/MediaMetadataRetriever. |
| `src/transfer/` | Spotify playlist transfer & sync | **D (Native Kotlin)** | OkHttp/Ktor Spotify web/sp_dc transfer client + WorkManager sync. |
| `src/analytics.rs` | Anonymous live session heartbeats (`tiyamusic-api.tiya.workers.dev`, platform `"android"`) | **D (Native Kotlin)** | Background coroutine heartbeat client registering `"android"` platform sessions without blocking playback. |
| `src/ui/` (`nowplaying.rs`, `pages.rs`, `karaoke.rs`, `theme.rs`, `preset.rs`) | `egui` UI, 30 JSON themes, Now Playing, Audio Format Details & Pipeline sheet | **D (Jetpack Compose)** | Material 3 Compose screens, dynamic artwork palette extraction (`Palette` API), animated Audio Format Details & Pipeline bottom sheet, 30 theme presets. |
| `src/vault.rs` | OS keyring + DPAPI | **D (Android Keystore)** | `EncryptedSharedPreferences` backed by Android Keystore AES-256-GCM. |
| `src/tray.rs`, `src/hotkeys.rs`, `src/rtss.rs`, `src/macos.rs` | Desktop tray, global hotkeys, RTSS, macOS Dock | **D (Platform Difference)** | Replaced by Android `MediaSession`, lock-screen/notification controls, headset/Bluetooth media buttons. |

---

## 3. Execution Phases

1. **Phase 1**: Repository inspection, architecture, feature matrix, build guide, license audit.
2. **Phase 2**: `/android` Gradle Kotlin DSL + Version Catalog (`libs.versions.toml`) + `audio-engine` Rust crate setup.
3. **Phase 3**: Theme system, adaptive navigation (Home, Library, Search, Playlists, Settings), persistent MiniPlayer.
4. **Phase 4**: Audio engine (`TiyaAudioEngine`, `AudioDspProcessor`, `AudioPipelineTelemetry`, Rust JNI `tiya_audio_engine`).
5. **Phase 5**: `TiyaPlaybackService` (`MediaSessionService`), foreground notifications, audio focus, headset/Bluetooth/USB DAC routing.
6. **Phase 6**: Room DB (v1 schema + migrations), DataStore preferences, MediaStore + SAF local library scanner.
7. **Phase 7**: 10-band EQ, presets, preamp, stereo balance, reverb, crossfeed, limiter.
8. **Phase 8**: Lyrics engine (LRC/YRC/QRC/KRC/embedded/external, tap-to-seek, offset, full-screen karaoke).
9. **Phase 9**: Online sources (YouTube Music InnerTube, Spotify transfer, ListenBrainz, TiyaMusic Analytics `"android"`).
10. **Phase 10**: Downloads (WorkManager), LRU streaming cache, Playlists CRUD & CSV/JSON export.
11. **Phase 11**: 30 themes, dynamic artwork colors, vinyl/spectrum/beat-reactive visuals, Audio Format Details & Pipeline sheet.
12. **Phase 12**: Unit tests, UI tests, Debug/Release APK & AAB build, GitHub Actions Android CI workflow inside `/android/.github` or documented workflow.
