# TiyaMusic v1.2.1 Release Notes (Windows 10 & Windows 11 x64)

> **Tagline:** *Your Music. Your World.*  
> **Author:** **Rituraj**  
> **Release:** Maintenance, Clippy & Windows CI release over TiyaMusic `v1.2.0` (`v0.4.0` baseline derived from `grapedjuice/ytm-rs`, `GNU GPL-3.0`)

---

## Highlights

- **Original TiyaMusic Brand Identity & Iconography:**
  - Deep charcoal background (`#121317`), dark graphite panels (`#181a21` / `#1e2027`), refined coral-pink accent (`#FF5C7C`), clean sans-serif typography (`Inter`), and custom resonance-arc + music-note icon assets (`assets/icon/icon.ico`, `assets/icon/icon.png`).
  - Default theme preset `tiyamusic` bundled as the default look (`30` embedded themes total).
- **Redesigned Native Desktop Interface (`egui` 0.37):**
  - **Left Navigation Sidebar:** Custom TiyaMusic emblem header, Discover (`Home`, `Explore`, `Search`), Library (`Library`, `Liked songs`, `Playlists`, `History`, `Downloads`), Social (`Listen together`), pinned/user playlists with drag-to-playlist drop targets, and bottom `Settings`.
  - **Home & Search Views:** Structured Quick Picks & song-grid cards with hairline borders, elevated Search **Top result** card, tabular digits for play counts and durations, and responsive column sizing.
  - **Floating Bottom Player Bar & Now Playing:** Floating rounded pill bar with accent Play/Pause control, progress/seek scrubber + A-B looping, **Audio settings** popover (`Equalizer` toggle, `Volume normalization`, quick jumps to Sound & EQ settings), and windowed Now Playing header access to **Lyrics**, **Up Next** queue panel, **Comments**, and **Fullscreen**.
  - **Settings Refinements:** Categorized Settings modal with coral active indicator bars and dark graphite section cards across Listening, Look, Accounts, and App categories.
- **Advanced Download File Organization (`Settings › Downloads › File Organization`):**
  - **Subfolder Layouts:** Toggle **Organize downloads into subfolders** to save tracks into `Artist/`, `Artist / Album/`, `Album/`, or the main `Music/TiyaMusic/` folder consistently across single-song, album, and playlist downloads.
  - **Dynamic Filename Customization:** Independent toggles for **Include track number in filename**, **Use artist name in filename** (ON by default), and **Include album name in filename** with strict `Track Number - Song Title - Artist - Album.ext` ordering (default `Title - Artist.ext`), safe Windows naming, and graceful omission of missing/`unknown`/`null` metadata.
  - **Embedded Lyrics & Optional Export:** Embeds lyrics directly into audio tags by default — writing ID3v2 `USLT` + binary `SYLT` synchronized lyrics on MP3 & WAV (alongside RIFF INFO), Vorbis `LYRICS` preserving timestamps on FLAC & OPUS, and iTunes lyrics atoms on M4A — without creating extra files unless **Save lyrics as separate files** (`LRC` or `TXT`) is explicitly enabled. Lyrics embedding errors notify via toast without interrupting downloads.
- **Multi-Format Audio Downloads (`M4A`, `MP3`, `OPUS`, `FLAC`, `WAV`):**
  - **Format & Quality Selector:** Interactive **Download Audio** dialog lets you pick **M4A** (default pass-through), **MP3** (`128`–`320 kbps`), **OPUS** (`128`–`256 kbps`), **FLAC**, or **WAV** with only format-appropriate quality options, estimated output size, and transparent distinction between lossless container encoding and compressed source audio.
  - **Built-in Offline Conversion & Metadata Engine:** Encodes all 5 formats natively offline (`mp3lame-encoder`, RFC 7845 Ogg Opus via `rusty-opus`, `flacenc`, PCM WAV) with automatic FFmpeg detection (`PATH`, `data\bin`, or `YTM_FFMPEG_PATH`/`TIYAMUSIC_FFMPEG_PATH`), full metadata & cover art preservation (`mp4ameta` + `lofty`), and synchronized LRC / plain-text lyrics tags + sidecars.
  - **Download Manager, Queue & Settings Integration:** Persisted defaults in **Settings › Downloads**, concurrent queue progress across downloading/converting/tagging stages, target filenames and format badges in **Library › Downloads**, cooperative cancellation with `.part` temp cleanup, retry support for failed downloads, and full in-app offline playback for all 5 formats.
- **Windows 10 & 11 Distribution & Safe Migration:**
  - Packaged Windows x64 release executable (`TiyaMusic.exe`), Inno Setup 6 installer (`TiyaMusic-Setup.exe`), and Portable ZIP (`TiyaMusic-Portable.zip`).
  - Non-destructive automatic migration from `%APPDATA%\ytm-rs\data` -> `%APPDATA%\TiyaMusic\data` and one-time promotion of legacy `ytm-rs` Windows Credential Manager secrets into the `tiyamusic` namespace.
  - Static C++/GCC runtime linking (`libstdc++` / `libwinpthread`) on Windows GNU builds so zero MinGW runtime DLLs are required on user machines.

---

## Release Artifacts (`dist/`)

| Artifact | Purpose |
| :--- | :--- |
| `TiyaMusic.exe` | Optimized standalone Windows x64 executable (`[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = true`) |
| `TiyaMusic-Setup.exe` | Inno Setup 6 installer (`TiyaMusic-setup-1.2.1.exe`) supporting per-user (no UAC) and optional all-users installs, Start Menu shortcuts, optional Desktop icon, `tiyamusic://` protocol registration, and clean uninstall |
| `TiyaMusic-Portable.zip` | Portable ZIP archive (`TiyaMusic-portable-1.2.1.zip`) with `TiyaMusic.exe`, `portable.txt`, `README.md`, and `LICENSE`, storing settings in a local `data\` folder |

---

## Known Notes & System Requirements

- **OS:** Windows 10 or Windows 11 (64-bit / x64).
- **Authentication UI:** Google & Spotify browser login windows require **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11 and modern Windows 10 systems). If missing, audio playback and browsing continue normally and sign-in reports a non-fatal error.
- **Windows 11 Backdrops (Mica / Acrylic):** Require OpenGL renderer (`glow`, default) and Windows 11 22H2+ (`build >= 22621`); `wgpu` falls back cleanly to standard opaque/themed surfaces.
- **Toolchain Notes:** MSVC builds (`x86_64-pc-windows-msvc`) statically link `WebView2LoaderStatic.lib`. Release packages do not bundle extra `.dll` files.
- **Updater & Hosted Services:** In-app updates point to `https://github.com/jcksprwx/TiyaMusic/releases`. Automated dev-channel updates do not run unless running a packaged copy (or testing with `YTM_UPDATE_FORCE=1`).
