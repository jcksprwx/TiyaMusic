<div align="center">
  <img src="assets/icon/icon.png" alt="TiyaMusic app icon" width="104">
  <h1>TiyaMusic</h1>
  <p><strong>Your Music. Your World.</strong> · Author: <strong>Rituraj</strong></p>
  <p>Fast, native YouTube Music desktop client for <strong>Windows, macOS, and Linux</strong> written in Rust with <code>egui</code> and <code>rodio</code> —<br>
  plus an in-progress native <strong>Android</strong> port, live website, and real-time analytics platform.</p>

  <p>
    <a href="https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.3.4"><img src="https://img.shields.io/badge/stable-v1.3.4-ff5c7c?style=flat-square" alt="Stable v1.3.4"></a>
    <a href="https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.3.5-beta.3"><img src="https://img.shields.io/badge/beta-v1.3.5--beta.3-ffb347?style=flat-square" alt="Beta v1.3.5-beta.3"></a>
    <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android-1b1d22?style=flat-square" alt="Platforms">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-ff5c7c?style=flat-square" alt="License: GPL-3.0"></a>
  </p>

  <p>
    <a href="https://tiyamusic.pages.dev">Website</a> ·
    <a href="https://github.com/jcksprwx/TiyaMusic/releases/latest">Download Stable</a> ·
    <a href="https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.3.5-beta.3">Download Beta</a> ·
    <a href="#whats-new">What's New</a> ·
    <a href="#features">Features</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#building-from-source">Build</a>
  </p>
</div>

---

## Why TiyaMusic

Most YouTube Music desktop apps embed the website inside a hidden Chromium shell. **TiyaMusic** renders its entire UI natively in Rust (`egui`), decodes and processes audio natively (`rodio` / `symphonia` / `rusty-opus`), and talks directly to YouTube Music APIs — giving you instant startup, deep charcoal & dark graphite native styling, Windows 11 Mica/Acrylic backdrops, dynamic album-art accents, and minimal memory usage (~130 MB while playing).

## Table of contents

- [What's New](#whats-new)
- [Project Ecosystem](#project-ecosystem)
- [Features](#features)
- [Installation](#installation)
- [Migration from ytm-rs](#migration-from-ytm-rs)
- [Usage](#usage)
- [Building from source](#building-from-source)
- [Notes](#notes)
- [Contributing](#contributing)
- [License](#license)
- [Acknowledgements](#acknowledgements)

## What's New

Recent updates across **v1.3.4** and **v1.3.5-beta.1 → v1.3.5-beta.3**:

- **Listening Recap & Share Cards:** Look back at your listening history with an interactive story view and downloadable share cards.
- **TiyaMusic Link (Phone ↔ PC Sync):** Pair your phone and PC over encrypted local LAN (mDNS) for remote playback control, queue handoff, optional listening history sync, and optional settings sync.
- **Library Cached Tab & History Pagination:** Browse and play cached songs offline from **Library › Cached**, with smooth scroll pagination for listening history.
- **Lyrics & Romanization Upgrades:** LRCLib word-timed lyrics, on-device Japanese kanji romanization (`lindera` + UniDic supplement), keep-selected-languages-in-original-script option, repeated LRC chorus support, and searchable lyrics language menus.
- **Waveform Seek Bar & Progress Bar Styles:** Optional waveform seek bar alongside TiyaMusic's **Wave Crest** (3-color album-art wave), **Wavy**, and **Classic** progress bar styles in **Settings › Appearance › Progress bar style** (fixed for floating rounded player bars in `v1.3.5-beta.3`).
- **Playback, Shuffle & Video:** Live HLS audio streams with a `LIVE` badge, **Speed & effects** presets (*Slowed*, *Daycore*, *Nightcore*, *Sped up*, bass boost), **Shuffle mode** (*Balanced* / *True random*), **3-state Smart shuffle**, Windows MediaFoundation H.264 video acceleration, high-refresh-rate pacing, and opt-in **DNS-over-HTTPS**.
- **Audio Format Details & Live Signal Pipeline:** Click the codec pill (`OPUS · 48 kHz`) in the bottom player bar to inspect live **Audio Specifications**, active **playback client**, **Output & Routing**, and an animated **Audio Pipeline** view.
- **Cassette Gear Play Animation & Dynamic Album-Art Accents:** Traditional cassette-gear play button animation and dynamic album-art color palettes across player bar controls and Wave Crest.
- **Multi-Format Downloads & Opus `.ogg` Option:** Built-in pure-Rust encoders (**M4A**, **MP3**, **OPUS**, **FLAC**, **WAV**) with full metadata/cover/lyrics tagging and an optional **Save Opus downloads as .ogg** toggle in **Settings › Downloads**.

## Project Ecosystem

| Component | Location | Stack | Purpose |
| --- | --- | --- | --- |
| **Desktop App** | [`src/`](src/) | Rust, `egui`, `eframe`, `rodio`, `symphonia` | Native Windows, macOS & Linux YouTube Music client |
| **Android App** | [`android/`](android/) | Kotlin, Jetpack Compose, Material 3, Media3, Rust DSP | Native Android port (`app-debug.apk` & AAB builds) |
| **Website** | [`website/`](website/) | HTML, CSS, JS (Cloudflare Pages) | Landing page, live stats, downloads & animated custom cursor |
| **Analytics API & Dashboard** | [`tiyamusic-analytics/`](tiyamusic-analytics/) | Cloudflare Workers, Hono, D1, Durable Objects, React | Privacy-first live session tracking & admin dashboard |

## Features

### Listening & Library
- **Your music feed:** Listen again, Quick picks, personal mixes (My Supermix, Discover Mix, and more), and mood filters.
- **Explore & search:** New releases, charts, and instant search across songs, albums, artists, and playlists.
- **Your library:** Liked songs, saved albums and playlists, history, and uploaded music (upload via **Library › Uploads** or drag-and-drop MP3/M4A/FLAC/OGG/WMA files). Podcasts supported when enabled.
- **Song lists & Queue:** Drag-and-drop queue and playlist reordering, multi-select actions, sidebar playlist pinning, in-list find filter, and playlist CSV export.
- **Playback:** Queue, song radio, dithered artist-spread shuffle and Smart shuffle, repeat modes, autoplay, sample-accurate gapless playback, crossfade, A-B looping, sleep timer, and Skip silence.
- **Sound DSP:** Volume normalization glide, 10-band equalizer with presets, pitch-preserving playback speed (`0.5x`–`2.0x`) & transpose (`±12` st), Bauer crossfeed, Mono/balance, `-1 dBFS` peak limiter.
- **Play on:** Local speakers/headphones (`cpal`) or AirPlay / AirPlay 2 & Chromecast speakers on your network.
- **Sound quality:** Up to 256 kbps Opus with YouTube Premium, or ~130–160 kbps Opus / AAC without it, with `yt-dlp` fallback for age-restricted tracks.
- **Songs, not music videos:** Automatically substitutes album audio for music videos, with one-click toggle in Now playing + SponsorBlock non-music skip segments.
- **Recognize song** *(experimental)*: WASAPI loopback audio fingerprinting to identify tracks playing on your PC.
- **Explicit content controls:** Hide explicit tracks cleanly across lists, queues, and autoplay, plus optional YouTube Restricted Mode.
- **Offline downloads & File Organization:** Download songs, albums, and playlists in **M4A** (default pass-through), **MP3** (`128`–`320 kbps`), **OPUS** (`128`–`256 kbps`), **FLAC**, or **WAV** with **Settings › Downloads › File Organization** (`Artist`, `Artist / Album`, `Album`, or flat folder layouts; `Track - Title - Artist - Album` naming), full metadata/cover art/album tagging, embedded lyrics (`USLT`/`SYLT`, Vorbis, iTunes atom), and `.lrc`/`.txt` export.

### Lyrics & Visual Identity
- **Built-in TiyaMusic & Classic themes + community marketplace:** Deep charcoal canvas, dark graphite surfaces, dynamic album-art or coral-pink accents, clean typography (`Inter` & bundled sans-serifs), plus 28+ community themes installable from **Settings › Themes**.
- **Word-synced Karaoke lyrics:** Multi-provider cascade (Better Lyrics SSE, Unison, BiniLyrics, Portato, Musixmatch, LRCLib word-timed, Legato, YouTube), smooth gradient wipe, on-device Japanese kanji romanization, translations, manual lyrics editing, and per-song timing offsets.
- **Animated background:** Kawarp GPU shader reacting smoothly to cover art & audio, fullscreen canvas, optional 24-band spectrum visualizer, and Apple Music animated covers.
- **Dynamic colour overrides:** Pick any accent colour or point `theme.conf` / `accent.txt` at external palette generators (`wallust` / `pywal`).

### Together & Connected
- **TiyaMusic Link:** Pair your phone and PC on your local network for encrypted playback control, queue handoff, and optional history/settings sync.
- **Listen together (Jam):** Host synced rooms up to 16 listeners via 6-character codes or `tiyamusic://jam/<CODE>` invite links.
- **Transfer from Spotify:** Import public playlists or private library / Liked Songs with doubtful-match review and resumable checkpoints.
- **Last.fm, ListenBrainz & Discord:** Offline-queued scrobbling and rich Discord activity presence.
- **Stream Deck remote:** Opt-in localhost WebSocket API (`127.0.0.1:26540`).

### Desktop Integration
- Custom frameless titlebar with Windows 11 Snap Layouts (`HTMAXBUTTON`) and Mica, MicaAlt, and Acrylic backdrops (OpenGL).
- System Media Transport Controls (SMTC / MPRIS / MediaPlayer), Taskbar Thumbnail Toolbar (`ITaskbarList3`), toast notifications, global media hotkeys, minimize/close to tray, strip & floating pill mini player (`Ctrl+M`), and Picture-in-Picture video mode.
- Automatic background updates with **Stable** and **Beta** channel switching (**Settings › About › Updates**).

## Installation

Installers and portable builds for **Windows (x64 & ARM64)**, **macOS (Apple Silicon & Intel)**, and **Linux (x64 & ARM64)** are published on [GitHub Releases](https://github.com/jcksprwx/TiyaMusic/releases):

- **Latest Stable:** [v1.3.4](https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.3.4)
- **Latest Beta:** [v1.3.5-beta.3](https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.3.5-beta.3)

<details open>
<summary><b>Windows 10 / Windows 11 Installer</b></summary>

1. Download `TiyaMusic-setup-<version>.exe` from [GitHub Releases](https://github.com/jcksprwx/TiyaMusic/releases).
2. Run the installer (per-user install into `\TiyaApps\TiyaMusic` with no UAC prompt by default, or all-users install).
3. Installs `TiyaMusic.exe`, registers `tiyamusic://` deep links, creates `\TiyaApps\TiyaMusic` Start Menu shortcuts, and adds an uninstaller in Windows Settings.

</details>

<details>
<summary><b>Windows Portable ZIP</b></summary>

1. Download `TiyaMusic-portable-<version>.zip` from [GitHub Releases](https://github.com/jcksprwx/TiyaMusic/releases).
2. Extract anywhere and launch `TiyaMusic.exe`.
3. While `portable.txt` sits alongside `TiyaMusic.exe`, all settings, caches, and self-updates stay inside the local `data\` folder instead of `%APPDATA%\TiyaMusic`.

</details>

Once installed, TiyaMusic checks for updates automatically (switchable between **Stable** and **Beta** in **Settings › About › Updates**). Behind shared networks/VPNs, set `YTM_GITHUB_TOKEN` to a read-only GitHub token to raise the API rate limit from 60 to 5,000 requests/hour.

TiyaMusic collects no personal listening histories or accounts; see [PRIVACY.md](PRIVACY.md) for every external service used.

## Migration from ytm-rs

Upgrading from upstream `ytm-rs` preserves your data, settings, offline downloads index, and sign-in sessions automatically:

- **Profile data & settings (`%APPDATA%\ytm-rs\data` → `%APPDATA%\TiyaMusic\data`):** Non-destructively copies existing settings (`app.ron`), `downloads.json`, cached lyrics, translations, playlists, and queues without deleting `%APPDATA%\ytm-rs\data`.
- **Authentication credentials (Windows Credential Manager):** Legacy `ytm-rs` credentials (Google session, Spotify `sp_dc`, Last.fm, ListenBrainz, proxy secrets) are promoted forward into the `tiyamusic` namespace.
- **Portable installs:** Copy your existing `data\` folder next to `TiyaMusic.exe` and `portable.txt`.

See [docs/MIGRATION_STRATEGY.md](docs/MIGRATION_STRATEGY.md) for full details.

## Usage

| To… | Do this |
| --- | --- |
| **Sign in** | **Settings › Account › Sign in with Google.** Unlocks your feed, library, likes, and history. |
| **Inspect Audio & Pipeline** | Click the codec pill (`OPUS · 48 kHz`) in the bottom player bar to open Audio Format Details & Signal Pipeline. |
| **Change Progress Bar Style** | **Settings › Appearance › Progress bar style** (`Wave Crest`, `Wavy`, or `Classic`). |
| **Switch Update Channel** | **Settings › About › Updates** to toggle between **Stable** and **Beta**. |
| **Listen together** | Click **Listen together** in the sidebar, start a jam, and share the 6-character code or `tiyamusic://jam/...` link. |
| **Transfer from Spotify** | **Settings › Connections › Transfer from Spotify** via public link or Spotify sign-in. |
| **Upload music** | **Library › Uploads › Upload music**, or drop MP3/M4A/FLAC/OGG/WMA files onto the window. |
| **Download songs** | Click **Download** on a song, album, playlist, or selection to pick **M4A**, **MP3**, **OPUS**, **FLAC**, or **WAV**. |
| **Scrobble plays** | Connect Last.fm or paste a ListenBrainz token in **Settings › Connections**. |
| **Customize theme** | Open **Settings › Themes** (`TiyaMusic` and `Classic` built in, plus community themes from the marketplace). |
| **Tune sound** | **Settings › Equalizer**, **Settings › Sound**, and **Settings › Playback**. |

## Building from source

### Desktop (Rust)

Install [Rust](https://rustup.rs/) and build:

```powershell
git clone https://github.com/jcksprwx/TiyaMusic.git
cd TiyaMusic
cargo build --release --locked
```

Output binary: `target\release\TiyaMusic.exe` *(see [docs/BUILD_PLAN.md](docs/BUILD_PLAN.md) for toolchain and Inno Setup installer packaging details)*.

### Android

See [`android/ANDROID_BUILD_GUIDE.md`](android/ANDROID_BUILD_GUIDE.md) for JDK 21, Android SDK 35, Gradle, and Rust `audio-engine` instructions.

## Notes

- UI and audio playback are 100% native; WebView2 child windows open only temporarily for Google/Spotify sign-in or Better Lyrics Cloudflare Turnstile checks.
- If a non-Premium signed-in track requires `yt-dlp` / JS runtime fallback, TiyaMusic automatically fetches verified binaries on first use.
- TiyaMusic is an unofficial client; upstream changes to YouTube Music or third-party lyrics/API services can affect playback, sign-in, or lyrics availability.

## Contributing

Bug reports, feature requests, and translations are welcome via [Issues](https://github.com/jcksprwx/TiyaMusic/issues) and [Discussions](https://github.com/jcksprwx/TiyaMusic/discussions). See [CONTRIBUTING.md](CONTRIBUTING.md) and [TRANSLATING.md](TRANSLATING.md) before opening a PR.

## License

TiyaMusic is free software licensed under the **GNU General Public License v3.0** ([LICENSE](LICENSE)), preserving all copyleft terms from upstream.

## Acknowledgements

TiyaMusic is a rebranding and design evolution based directly on **[`grapedjuice/ytm-rs`](https://github.com/grapedjuice/ytm-rs)** (GPL-3.0). Deep gratitude to **grapedjuice** and all upstream `ytm-rs` contributors whose engineering powers this client, as well as:

- [egui](https://github.com/emilk/egui), [rodio](https://github.com/RustAudio/rodio), Symphonia, `rusty-opus`, `rusty_mp3`, `flacenc`, `lofty`, `mp4ameta`, and `lindera`
- [yt-dlp/ejs](https://github.com/yt-dlp/ejs) QuickJS stream challenge solver
- [Better Lyrics](https://github.com/better-lyrics) (Kawarp shader & community themes, credited individually)
- [SongRec](https://github.com/marin-m/SongRec) (GPL-3.0 audio fingerprinting)
- Bundled fonts: Inter, DM Sans, Google Sans Flex, Figtree, Instrument Sans (SIL OFL 1.1) and Lucide icons (ISC)
