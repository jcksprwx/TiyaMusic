# TiyaMusic Android — License & Third-Party Dependency Audit

## 1. Project License Compatibility
- **TiyaMusic Desktop** is licensed under **GPL-3.0-only** (`Cargo.toml`).
- **TiyaMusic Android** (`android/`) is also distributed under **GPL-3.0-only**, ensuring full license compatibility for any Rust DSP/audio code ported from `src/audio/`.

## 2. Desktop Rust Dependencies Audit for Android
| Dependency | Desktop Use | Android Reusability | License |
| :--- | :--- | :--- | :--- |
| `symphonia` (`0.5.5`) | FLAC, AAC, MP3, WAV, OGG, ALAC decoding | **Reusable** (`audio-engine` / NDK) | MPL-2.0 (GPL-3.0 compatible) |
| `rubato` (`5.1.0`) | High-quality Sinc resampler | **Reusable** (pure Rust) | MIT |
| `serde`, `serde_json` | JSON serialization | **Reusable** (pure Rust) | MIT / Apache-2.0 |
| `eframe` / `egui` / `winit` | Desktop windowing & immediate-mode UI | **Not reused** -> Replaced by Jetpack Compose + Material 3 | MIT / Apache-2.0 |
| `cpal` / `rodio` | Desktop audio output | **Replaced** -> Android `AudioTrack` / `Media3` / `Oboe` | Apache-2.0 |
| `windows` / `objc2` / `souvlaki` | Desktop OS integration | **Not reused** -> Android `MediaSessionService` & Keystore | MIT / Apache-2.0 |
| `keyring` | Desktop credential manager | **Replaced** -> Android Keystore (`EncryptedSharedPreferences`) | MIT / Apache-2.0 |

## 3. Android Dependencies Audit
All Android dependencies are open-source and GPL-3.0-compatible:
- **Jetpack Compose, Material 3, Navigation, Room, DataStore, WorkManager, Media3, Hilt, Palette**: Apache-2.0
- **OkHttp / Retrofit / kotlinx.serialization / Coil**: Apache-2.0
- **JUnit 4 / Truth / Turbine / MockK**: EPL-1.0 / Apache-2.0 / MIT
