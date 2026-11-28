<div align="center">
  <img src="assets/icon/icon.png" alt="TiyaMusic app icon" width="96">
  <h1>TiyaMusic <a href="https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.2.0"><code>v1.2.0</code></a></h1>
  <p><strong>Your Music. Your World.</strong> · Author: <strong>Rituraj</strong></p>
  <p>Fast, native desktop YouTube Music client for Windows 10 &amp; Windows 11 x64, built in Rust with <code>egui</code> and <code>rodio</code>.<br>
  No Electron, no hidden browser player, and around 130 MB of memory while playing.</p>

  <p>
    <a href="https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.2.0"><img src="https://img.shields.io/badge/version-v1.2.0-ff5c7c?style=flat-square" alt="Version v1.2.0"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-1b1d22?style=flat-square" alt="Platform: Windows 10 | 11 x64">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-ff5c7c?style=flat-square" alt="License: GPL-3.0"></a>
  </p>

  <p>
    <a href="https://github.com/jcksprwx/TiyaMusic/releases/latest">Download</a> ·
    <a href="#features">Features</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#migration-from-ytm-rs">Migration</a> ·
    <a href="#building-from-source">Build from source</a> ·
    <a href="#acknowledgements">Acknowledgements</a>
  </p>
</div>

## Why TiyaMusic

Most YouTube Music desktop apps embed the website inside a hidden Chromium shell. **TiyaMusic** draws its entire interface natively in Rust (`egui`), decodes and processes audio natively (`rodio` / Symphonia / `rusty-opus`), and connects straight to YouTube Music APIs — giving you instant startup, deep charcoal & dark graphite native styling with refined coral-pink accents, Windows 11 Mica/Acrylic backdrops, and minimal memory overhead.

## Table of contents

- [Why TiyaMusic](#why-tiyamusic)
- [Features](#features)
- [Installation](#installation)
- [Migration from ytm-rs](#migration-from-ytm-rs)
- [Usage](#usage)
- [Building from source](#building-from-source)
- [Notes](#notes)
- [Contributing](#contributing)
- [License](#license)
- [Acknowledgements](#acknowledgements)

## Features

**Listening**
- **Your music feed:** Listen again, Quick picks, personal mixes (My Supermix, Discover Mix, and more), and mood filters.
- **Explore and search:** New releases, charts, and instant search across songs, albums, artists, and playlists.
- **Your library:** Liked songs, saved albums and playlists, history, and uploaded music (upload via **Library › Uploads** or drag-and-drop MP3/M4A/FLAC/OGG/WMA files). Podcasts supported when enabled.
- **Song lists & Queue:** Drag-and-drop queue and playlist reordering, sidebar playlist pinning, in-list find filter.
- **Playback:** Queue, song radio, dithered artist-spread shuffle and Smart shuffle, repeat modes, autoplay, sample-accurate gapless playback, crossfade, A-B looping, sleep timer, and Skip silence.
- **Sound DSP:** Volume normalization glide, 10-band equalizer with presets, pitch-preserving playback speed (`0.5x`–`2.0x`) & transpose (`±12` st), Bauer crossfeed, Mono/balance, `-1 dBFS` peak limiter.
- **Play on:** Local speakers/headphones (`cpal`) or AirPlay / AirPlay 2 speakers on your network.
- **Sound quality:** Up to 256 kbps Opus with YouTube Premium, or ~130–160 kbps Opus / AAC without it, with `yt-dlp` fallback for age-restricted tracks.
- **Songs, not music videos:** Automatically substitutes album audio for music videos, with one-click toggle in Now playing + SponsorBlock non-music skip segments.
- **Recognize song** *(experimental)*: WASAPI loopback audio fingerprinting to identify tracks playing on your PC.
- **Explicit content controls:** Hide explicit tracks cleanly across lists, queues, and autoplay, plus optional YouTube Restricted Mode.
- **Offline downloads & File Organization:** Download songs, albums, and playlists in **M4A** (default pass-through), **MP3** (`128`–`320 kbps`), **OPUS** (`128`–`256 kbps`), **FLAC**, or **WAV** with **Settings › Downloads › File Organization** customization (`Artist`, `Artist / Album`, `Album`, or flat folder layouts; dynamic `Track - Title - Artist - Album` naming), full metadata/cover art tagging, embedded lyrics (`USLT`/`SYLT`, Vorbis, iTunes atom), and optional `.lrc`/`.txt` file export.

**Lyrics and Visual Identity**
- **Flagship TiyaMusic theme & 29 more:** Default deep charcoal canvas (`#121317`), dark graphite surfaces, refined coral-pink accent (`#FF5C7C`), clean modern typography (`Inter` & bundled sans-serifs), plus Classic, Fluent, and 27 Better Lyrics community themes.
- **Word-synced Karaoke lyrics:** Multi-provider cascade (Better Lyrics SSE, Unison, BiniLyrics, Portato, Musixmatch, LRCLib, Legato, YouTube), smooth gradient wipe, romanization, translations, and per-song timing offsets.
- **Animated background:** Kawarp GPU shader reacting smoothly to cover art & audio, fullscreen canvas, optional 24-band spectrum visualizer, and Apple Music animated covers.
- **Dynamic colour overrides:** Pick any accent colour or point `theme.conf` / `accent.txt` at external palette generators (`wallust` / `pywal`).

**Together and Connected**
- **Listen together (Jam):** Host synced rooms up to 16 listeners via 6-character codes or `tiyamusic://jam/<CODE>` invite links.
- **Transfer from Spotify:** Import public playlists or private library / Liked Songs with doubtful-match review and resumable checkpoints.
- **Last.fm, ListenBrainz & Discord:** Offline-queued scrobbling and rich Discord activity presence.
- **Stream Deck remote:** Opt-in localhost WebSocket API (`127.0.0.1:26540`).

**Windows 10 & Windows 11 Integration**
- Custom frameless titlebar with Windows 11 Snap Layouts support (`HTMAXBUTTON`).
- Windows 11 Mica, MicaAlt, and Acrylic backdrops (when using OpenGL).
- System Media Transport Controls (SMTC), Taskbar Thumbnail Toolbar (`ITaskbarList3`), Windows toast notifications, global media hotkeys, minimize/close to tray, strip & floating pill mini player (`Ctrl+M`), and Picture-in-Picture video mode.
- Automatic background updates from the TiyaMusic repository (`Settings › About › Updates`).

## Installation

Installers and portable builds for **Windows 10 and Windows 11 x64** (**v1.2.0**) are published on the [latest release](https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.2.0) (see [RELEASE_NOTES.md](RELEASE_NOTES.md)).

Once installed, TiyaMusic checks for updates automatically (configurable or switchable to nightly builds in **Settings › About › Updates**). Behind shared networks/VPNs, set `YTM_GITHUB_TOKEN` to a read-only GitHub token to raise the API rate limit from 60 to 5,000 requests/hour.

TiyaMusic sends zero telemetry or crash reporting; see [Privacy](PRIVACY.md) for every external service used.

<details open>
<summary><b>Windows 10 / Windows 11 x64 Installer</b></summary>

1. Download `TiyaMusic-setup-1.2.0.exe` from the [v1.2.0 release](https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.2.0).
2. Run the installer (per-user install by default with no UAC prompt, or choose all-users install).
3. Installs `TiyaMusic.exe`, registers `tiyamusic://` deep links, creates Start Menu shortcuts, and adds an uninstaller in Windows Settings.

</details>

<details>
<summary><b>Windows Portable ZIP</b></summary>

1. Download `TiyaMusic-portable-1.2.0.zip` from the [v1.2.0 release](https://github.com/jcksprwx/TiyaMusic/releases/tag/v1.2.0).
2. Extract anywhere and launch `TiyaMusic.exe`.
3. While `portable.txt` sits alongside `TiyaMusic.exe`, all settings, caches, and self-updates stay inside the local `data\` folder instead of `%APPDATA%\TiyaMusic`.

</details>

## Migration from ytm-rs

Upgrading from upstream `ytm-rs` preserves your data, settings, offline downloads index, and sign-in sessions automatically:

- **Profile data & settings (`%APPDATA%\ytm-rs\data` -> `%APPDATA%\TiyaMusic\data`):** On first launch in standard mode, TiyaMusic non-destructively copies existing settings (`app.ron`), `downloads.json`, cached lyrics, translations, playlists, and queues into `%APPDATA%\TiyaMusic\data` without deleting or modifying `%APPDATA%\ytm-rs\data`. Your existing `ytm-rs` default theme seamlessly upgrades to TiyaMusic while custom chosen themes stay selected.
- **Authentication credentials (Windows Credential Manager):** TiyaMusic reads legacy `ytm-rs` credentials (Google session, Spotify `sp_dc`, Last.fm, ListenBrainz, proxy secrets) on first read and promotes them forward into the `tiyamusic` Credential Manager namespace—while leaving legacy entries untouched and respecting explicit sign-out.
- **Portable installs:** Copy your existing `data\` folder next to `TiyaMusic.exe` and `portable.txt`; portable credentials and settings work immediately.

See [docs/MIGRATION_STRATEGY.md](docs/MIGRATION_STRATEGY.md) for the complete technical migration & rollback details.

## Usage

| To… | Do this |
| --- | --- |
| **Sign in** | **Settings › Account › Sign in with Google.** Unlocks your feed, library, likes, and history. |
| **Listen together** | Click **Listen together** in the sidebar, start a jam, and share the 6-character code or `tiyamusic://jam/...` link. |
| **Transfer from Spotify** | **Settings › Connections › Transfer from Spotify** via public link or Spotify sign-in. |
| **Upload music** | **Library › Uploads › Upload music**, or drop MP3/M4A/FLAC/OGG/WMA files onto the window. |
| **Download songs** | Click **Download** on a song, album, playlist, or selection to pick **M4A**, **MP3**, **OPUS**, **FLAC**, or **WAV** + quality, or set defaults in **Settings › Downloads** (`Music\TiyaMusic`). |
| **Scrobble plays** | Connect Last.fm or paste a ListenBrainz token in **Settings › Connections**. |
| **Customize theme** | Open **Settings › Themes** (`TiyaMusic` default or 29 other presets). |
| **Tune sound** | **Settings › Equalizer**, **Settings › Sound**, and **Settings › Playback**. |
| **Tune lyrics** | **Settings › Lyrics** configures provider order, translation language, and timing offsets. |

## Building from source

Install [Rust](https://rustup.rs/) and build for Windows 10/11 x64:

```powershell
git clone https://github.com/jcksprwx/TiyaMusic.git
cd TiyaMusic
cargo build --release --locked
```

Output binary: `target\release\TiyaMusic.exe` *(see [docs/BUILD_PLAN.md](docs/BUILD_PLAN.md) for MSVC vs. WinLibs GNU toolchain details and Inno Setup installer packaging)*.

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

- [egui](https://github.com/emilk/egui), [rodio](https://github.com/RustAudio/rodio), Symphonia, `rusty-opus`, `flacenc`, `lofty`, `mp4ameta`, and `mp3lame-encoder`
- [yt-dlp/ejs](https://github.com/yt-dlp/ejs) QuickJS stream challenge solver
- [Better Lyrics](https://github.com/better-lyrics) (Kawarp shader & community themes, credited individually)
- [SongRec](https://github.com/marin-m/SongRec) (GPL-3.0 audio fingerprinting)
- Bundled fonts: Inter, DM Sans, Google Sans Flex, Figtree, Instrument Sans (SIL OFL 1.1) and Lucide icons (ISC)
