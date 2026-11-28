# TiyaMusic Architecture (Baseline: `ytm-rs` v0.4.0)

> **Target Platform:** Windows 10 and Windows 11 x64  
> **Upstream Baseline:** [`grapedjuice/ytm-rs`](https://github.com/grapedjuice/ytm-rs) (`Cargo.toml` v0.4.0, Rust `edition = "2024"`, `GPL-3.0-only`)  
> **Scope:** Complete architectural map of the unmodified baseline codebase prior to rebranding and redesign.

---

## 1. System Overview

`ytm-rs` is a native Rust desktop YouTube Music client. Unlike Electron or Tauri wrappers that embed the `music.youtube.com` web player, `ytm-rs` renders its entire user interface natively with `eframe`/`egui` (`0.37.0`), decodes and processes audio natively on a dedicated audio thread via `rodio` (`0.22.2`) and `cpal`/`symphonia`/`rusty-opus`, and speaks directly to YouTube Music's `WEB_REMIX`, `visionOS`, and `ANDROID_VR` InnerTube endpoints over `reqwest` + `tokio`.

Temporary system webview windows (`tao` + `wry`, backed by **WebView2** on Windows) are spawned strictly in isolated short-lived child processes for:
- Google account sign-in (`--login`)
- Spotify account sign-in (`--login-spotify`)
- Better Lyrics Cloudflare Turnstile verification (`--turnstile`)

### High-Level Process & Thread Topology

```text
+-----------------------------------------------------------------------------+
| Main Process (ytm-rs.exe)                                                   |
|                                                                             |
|  [UI Thread / eframe::App (src/ui/mod.rs)]                                  |
|   - egui 0.37.0 (glow/OpenGL default, or opt-in wgpu/Vulkan)                |
|   - Win32 window subclasses (titlebar.rs, mini.rs, backdrop.rs, thumbbar.rs)|
|   - Drains Backend Resp, AudioEvent, MediaControlEvent, Remote Cmds/frame   |
|         |                             |                           |         |
|         | Req / Resp                  | AudioCmd / AudioEvent     |         |
|         v (crossbeam_channel)         v (crossbeam + atomics)     v         |
|  [Backend Tokio Runtime]        [Audio Engine Thread]      [OS Workers]     |
|   (src/backend.rs)               (src/audio.rs)             - tray.rs       |
|   - ytmapi / ytm                 - rodio MixerDeviceSink    - hotkeys.rs    |
|   - webmusic / innertube         - Tempo -> Meter -> Eq ->  - notify.rs     |
|   - jsc (rquickjs worker)          Stereo -> Limiter        - awake.rs      |
|   - stream::download (4 workers) - AirPlay / AP2 sender     - discord.rs    |
|   - lyrics / translate / canvas  - Output device hot-swap   - remote.rs     |
|   - downloads / transfer / jam                              - deeplink pipe |
+-----------------------------------------------------------------------------+
         | (spawns short-lived child processes)
         +--> ytm-rs.exe --login <dir>          (WebView2 Google OAuth/cookie)
         +--> ytm-rs.exe --login-spotify <dir>  (WebView2 Spotify sp_dc cookie)
         +--> ytm-rs.exe --turnstile <dir>      (WebView2 Turnstile JWT)
         +--> update.exe --apply-update ...     (Staged self-update helper)
```

---

## 2. Main Application Entry Point (`src/main.rs`)

`src/main.rs` (`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`) orchestrates startup in a strict sequence before handing control to `eframe::run_native`:

1. **Linux Allocator Tuning (non-Windows):** Sets `M_ARENA_MAX=2` and `M_MMAP_THRESHOLD=128 KiB` on glibc Linux.
2. **Staged Self-Updater (`update::apply_main()`):** If launched with `--apply-update` from `<data_dir>/updates/update.exe`, waits for the parent PID to exit, executes the Inno Setup installer (or swaps portable binaries), and optionally relaunches.
3. **Relaunch Synchronization (`update::wait_for_predecessor()`):** If launched with `--after=<pid>`, waits via Win32 `OpenProcess`/`WaitForSingleObject` until the previous process exits.
4. **Child-Process Webview Modes:** Checks CLI flags `--login`, `--login-spotify`, and `--turnstile`; initializes `proxy::init` (via `YTM_PROXY_CHILD`) and `i18n::init` from args, then enters `login::child_main` or `turnstile::child_main` using `tao` + `wry` and exits after printing the result to `stdout`.
5. **Single-Instance & Deep-Link Handoff (`src/deeplink.rs`):**
   - `deeplink::from_args()` checks for `ytm-rs://jam/<CODE>` or `https://grapedjuice.github.io/ytm-rs/jam/?c=<CODE>`.
   - If another instance is already serving the per-user Windows named pipe (`\\.\pipe\ytm-rs-jam-<user>`), forwards either the jam code or `"show"` (`AllowSetForegroundWindow(ASFW_ANY)`) and exits immediately.
6. **Logging & Native Crash Handler (`init_logging()`, `log_native_crashes()`):**
   - Release builds rotate `ytm-rs.log` -> `ytm-rs.prev.log` inside `data_dir()` (`YTM_LOG` overrides).
   - Hooks `std::panic::set_hook` and on Windows installs `SetUnhandledExceptionFilter` to record native C/driver exception codes, DLL path, and module offset before crashing.
7. **Environment & Data Directory (`data_dir()`):**
   - Priority: `YTM_DATA_DIR` env var -> `<exe_dir>/data` if `portable.txt` sits beside the executable -> OS app data directory (`directories::ProjectDirs::from("", "", "ytm-rs")`, i.e., `%APPDATA%\ytm-rs\data` on Windows).
8. **Window & Renderer Initialization:**
   - Resolves custom titlebar (`ui::init_titlebar`), renderer (`renderer::init`: OpenGL `glow` default or `wgpu` Vulkan), transparent viewport flags (`backdrop::init` for Win11 Mica/Acrylic, `ui::init_pill` for experimental OpenGL pill mini player).
   - Configures `eframe::NativeOptions` (`DEFAULT_SIZE = [1200.0, 780.0]`, `MIN_SIZE = [760.0, 480.0]`, `persistence_path = data_dir().join("app.ron")`, 0 MSAA/depth/stencil).
9. **App Creation Callback:**
   - Initializes `i18n`, `theme` styles/fonts, `deeplink::listen(wake)`, `notify::look_up()`, `deeplink::register_protocol()` (if installed release build), `audio::spawn`, `backend::Backend::new`, `images::HttpImages`, Win32 HWND hooks (`appicon`, `fullscreen`, `ui::titlebar`, `ui::mini`, `backdrop`, `media::Media` + `ThumbBar`), GPU `shader::Background` + `shader::install_glass`, and constructs `ui::App`.
10. **OpenGL Startup Fallback:** If `eframe::run_native` fails at startup with an OpenGL/Glutin error and `wgpu` (`Vulkan`) is available, relaunches with `--renderer-retry` and persists `wgpu` on success.

---

## 3. UI Architecture (`src/ui/*`, `src/theme.rs`, `src/preset.rs`, `src/shader.rs`)

### 3.1 Rendering Stack & GPU Shaders
- **Default Renderer:** `eframe::Renderer::Glow` (OpenGL). Required for Windows 11 DWM backdrop transparency (`backdrop.rs`), frosted glass (`shader::frost`), and the experimental shaped pill mini player (`mini.rs`).
- **Opt-in Renderer:** `eframe::Renderer::Wgpu` (`wgpu 30.0.1`, configured for **Vulkan** on Windows/Linux and **Metal** on macOS in `src/renderer.rs`, tuned with `MemoryHints::MemoryUsage`).
- **Animated Background Shader (`src/shader.rs`):** Port of Better Lyrics' *Kawarp* shader implemented in both **GLSL** (OpenGL) and **WGSL** (wgpu). Runs a single fragment pass over two 64x64 pre-blurred cover textures (`src/art.rs`) with two-octave simplex noise domain warping, audio-reactive scale/speed, rotation, saturation, contrast, dimming, and dithering.
- **Frosted Glass (`shader::frost`):** OpenGL-only multipass screen-region blur/frost effect (`shader.rs`) used by themes on floating player bars, top bars, and menus.

### 3.2 Layout & Module Map (`src/ui/`)

| Module | Responsibility |
| :--- | :--- |
| `src/ui/mod.rs` | Root `App` state, `eframe::App::update()` frame loop, `raw_input_hook`, state persistence (`app.ron`), navigation history (`Page` enum), `Action` queue |
| `src/ui/shell.rs` | App chrome: animated page background, collapsible sidebar / icon rail (`sidebar_w` / `rail_w`), top navigation & search bar + suggestions dropdown, docked/floating player bar, resizable queue drawer, toast notifications |
| `src/ui/pages.rs` | Page bodies (`Home`, `Explore`, `Mood`, `Library`, `Search`, `Album`, `Playlist`, `Artist`, `Transfer`, `Jam`) + modal `SettingsTab` sheet (18 tabs across 4 groups) |
| `src/ui/nowplaying.rs` | Slide-up Now Playing overlay (`NpTab`: `Lyrics`, `UpNext`, `Comments`, `Art`), cover/video canvas display, ambient video glow, 24-band spectrum visualizer, fullscreen mode |
| `src/ui/karaoke.rs` | Better Lyrics (`@braccato/core` 1.16) port: word/syllable-by-syllable gradient wipe, letter-wave animation, word bounce, per-glyph Gaussian drop-shadow glow, instrumental break indicators, dual-singer alignment, romanization & translation lines |
| `src/ui/mini.rs` | Mini player modes: resizable strip (`Ctrl+M`), experimental OpenGL floating pill + expandable lyrics card (`cfg!(windows)` shaped window), and Picture-in-Picture video mode with aspect-locked `WM_SIZING` |
| `src/ui/titlebar.rs` | Custom frameless titlebar (`56pt` header, curved top-right notch or classic square buttons), edge/corner resize, drag strips, double-tap touch handling, Windows 11 Snap Layouts (`HTMAXBUTTON` subclass), Intel OpenGL `WS_CAPTION` workaround |
| `src/ui/widgets.rs` | Custom-painted UI primitives, cover art rendering, `named()` AccessKit screen-reader annotations, context menus, skeleton loaders |
| `src/ui/actions.rs` | Dispatches queued `Action` intents and keyboard shortcuts (`Space`, `Ctrl+K`, `Ctrl+F`, `Ctrl+M`, `F`/`F11`, `L`, `Z`, etc.) |
| `src/ui/responses.rs` | Applies `Backend` responses (`Resp`), `AudioEvent`s, OS `MediaControlEvent`s, and `Remote` WebSocket commands per frame |
| `src/ui/playback.rs` | Queue playback orchestration, song-vs-music-video substitution (`playing_as`), SponsorBlock jump checks, prefetch/gapless staging triggers, session resume |
| `src/ui/queue.rs` & `shuffle.rs` | Play queue state, repeat modes (`Off`/`All`/`One`), Spotify-style dithered artist-spread shuffle, Smart Shuffle mix top-ups |
| `src/ui/lists.rs` & `collections.rs` | Cached albums/playlists, optimistic local edits (reorder, add, remove), pinned sidebar playlists |
| `src/ui/find.rs` & `row_drag.rs` | In-list live search filter/sorting and multi-row drag-and-drop reordering / drop-to-playlist |
| `src/ui/ab_loop.rs` & `resume.rs` | Seek bar right-click A-B loop repeat and long-track/podcast resume position memory |
| `src/ui/comments.rs` | Now Playing Comments panel (Top/Newest sort, inline replies, posting comments/replies, likes) |
| `src/ui/ratings.rs` | Like/dislike state sync, hold-to-unlike protection, dim/skip disliked track options |
| `src/ui/dialogs.rs` & `notes.rs` | Modals (create/edit playlist, cover picker, duplicate prompts, collaborator invite, clear cache, download confirmation) & GitHub release notes Markdown renderer |
| `src/ui/palette.rs` | Command palette (`Ctrl+K`) searching pages, settings, playlists, and playback actions |
| `src/ui/integrations.rs` & `presence.rs` | Frame sync for Discord RPC, Last.fm, ListenBrainz, Stream Deck remote, SMTC, song notifications, and Discord Rich Presence preview/editor |
| `src/ui/jam.rs` | Listen Together room UI, host broadcast state, and guest drift-correction sync (`MAX_DRIFT = 350ms`) |
| `src/ui/transfer.rs` | Spotify transfer wizard UI, doubtful-match review screen, and persistent sidebar progress card |
| `src/ui/recognize.rs` | Song recognition listening card (inline overlay or always-on-top mini window when app is backgrounded) |
| `src/ui/hotkeys.rs` | Global shortcut capture dialog and dispatch |
| `src/ui/lyric_prefs.rs` | Per-song lyric source overrides, provider priority list, timing offsets, smoothed lyrics clock |
| `src/ui/account.rs` | Google/Spotify login triggers and local audio file upload dialog (`mp3`, `m4a`, `flac`, `ogg`, `wma`) |
| `src/ui/arrive.rs`, `bar_swipe.rs`, `colorpick.rs`, `pace.rs`, `seek_wheel.rs`, `undo.rs`, `vector.rs`, `wheel.rs`, `dev.rs` | Cascade entry animations, touch swipe gestures, HSV color picker, frame pacing, mouse-wheel seek/smooth scroll, undo stack, SVG icon rasterizer, and `YTM_*` automated screenshot/dev hooks |

### 3.3 Themes, Fonts & Localization
- **Theme Engine (`src/preset.rs`, `src/theme.rs`):** `build.rs` embeds **30 JSON theme presets** (`assets/themes/presets/*.json`) and **30 cover thumbnails** (`assets/themes/covers/*.jpg`). Includes 3 native presets (`ytm-rs`, `classic`, `fluent`) and 27 Better Lyrics community ports (`apple-music`, `material3`, `spicy-for-ytm`, `recover-theme`, `spinning-record`, etc.). Also supports dynamic `theme.conf` / `accent.txt` watching for tools like `wallust`/`pywal`.
- **Fonts (`assets/fonts/`):** Bundles **Inter**, **DM Sans**, **Google Sans Flex**, **Figtree**, **Instrument Sans**, and **Lucide** icon font (`lucide.ttf`), plus system font lookup via `skrifa` / `fontique`.
- **Localization & Bidi (`src/i18n.rs`, `src/bidi.rs`, `locales/`):** Built-in `fluent-templates` supporting **21 languages** (`en-US` source + 20 translations), plus `unicode-bidi` visual reordering and vendored `epaint` RTL layout fixes.

---

## 4. Audio Playback Engine (`src/audio.rs`, `src/audio/*`, `src/stream.rs`, `src/opus.rs`, `src/hls.rs`)

### 4.1 Buffering & Decoding (`src/stream.rs`, `src/opus.rs`, `src/hls.rs`)
- **`stream::Shared` Parallel HTTP Buffer:** Splits files into a `64 KiB` initial block (for fast decoder startup) followed by `256 KiB` blocks fetched by `4` concurrent HTTP range workers (`20 s` stall timeout, `6` retries, automatic URL refresh on HTTP 403). Prefetching caps at `2` head blocks (`HEAD_BLOCKS`); files `>= 40 MiB` switch to a sliding memory window (`40` blocks ahead, `8` behind).
- **`TrackDecoder` Formats:**
  - **Opus in WebM (itags 251 / 774):** Demuxed with `symphonia` (`MkvReader`) and decoded by pure-Rust `rusty-opus` (`48 kHz`) with `80 ms` seek preroll and `DiscardPadding` tail trimming (`src/opus.rs`).
  - **AAC in MP4 (itags 140 / 139 / 141) & RSS Podcast MP3/M4A:** Decoded via `rodio::Decoder` (Symphonia ISO-MP4/AAC/MP3) wrapped in `Mp4Trim`, which parses the MP4 `moov/trak/edts/elst` edit list to trim priming silence and trailing padding for sample-accurate gapless playback.
  - **HLS Audio (`src/hls.rs` & `src/hls/transport.rs`):** Supports Apple packed-audio ADTS segments (visionOS HLS fallback itag 234) and MPEG-TS multiplexed AAC segments (Safari HLS backup stream via `mpeg2ts-reader`), decoded frame-by-frame with Symphonia's `AacDecoder`.

### 4.2 DSP Pipeline & Output Routing (`src/audio.rs`, `src/audio/*`, `src/destination.rs`, `src/airplay.rs`)
One dedicated OS thread owns the `rodio::MixerDeviceSink` (`cpal` output) and `rodio::Player`s:

```text
TrackDecoder
  └─> Tempo (WSOLA time-stretch 0.5x–2.0x + band-limited resampler + ±12 st transpose)
        └─> Meter (RMS level, 24-band Spectrum, loudness norm glide, pause/seek/crossfade, GaplessGate)
              └─> rodio::Mixer (supports dual-player crossfade & sample-accurate gapless chaining)
                    └─> Eq (10-band biquad peaking filters: 31.25 Hz – 16 kHz, 10 presets)
                          └─> Stereo (Bauer crossfeed Off/Light/Medium/Strong, Mono, L/R balance)
                                └─> Limiter (2 ms lookahead peak limiter capped at -1 dBFS / 0.891)
                                      └─> cpal Sound Card  OR  AirPlay / AirPlay 2 RTP Stream
```

- **Device & Output Routing (`src/destination.rs`, `src/airplay.rs`):**
  - **Local:** `cpal` default or selected audio device, with automatic `DeviceLost` recovery.
  - **AirPlay / AirPlay 2 (`src/airplay.rs`, `airplay/ap2.rs`, `airplay/pair.rs`):** Opt-in mDNS discovery (`mdns-sd`, gated by local network permission toggle) supporting classic RAOP and AirPlay 2 transient HomeKit pairing (`SRP` over 3072-bit group + `ChaCha20-Poly1305` + binary `plist`), streaming ALAC/PCM RTP packets with 2-second latency compensation (`AudioStatus::latency`).

---

## 5. YouTube Music Authentication & API Integration

### 5.1 Authentication & Credential Storage (`src/login.rs`, `src/vault.rs`, `src/webmusic.rs`)
- **Sign-in Flow:** `login::spawn` launches `ytm-rs.exe --login <profile_dir>` using `tao` + `wry` (WebView2). `proxy::webview` disables Chromium device-bound sessions so cookies remain portable. Once redirected to `https://music.youtube.com/`, extracts `Cookie` headers (requiring `SAPISID`) and cleans up the temporary browser profile.
- **Credential Vault (`src/vault.rs`):** Stores `"google session"` (and `"spotify sp_dc"`, `"lastfm"`, `"listenbrainz"`, `"proxy"`) in **Windows Credential Manager** via `keyring` (`3.6.3`), automatically splitting secrets exceeding Windows' 2,560-byte credential limit into `"<key> #2"`, `"<key> #3"`, etc. Includes one-time migration from legacy plain-text `account.json` / `rustypipe_cache.json`.
- **Session Management (`src/webmusic.rs`, `src/ytmapi.rs`):** Computes `SAPISIDHASH` authorization headers, rotates session cookies periodically (`Account::rotate`), handles Google session revocation (`Revoked`), supports brand channel switching (`X-Goog-PageId`), and stores signed-in `visitorData`.

### 5.2 InnerTube API & Stream Resolution (`src/ytmapi.rs`, `src/ytm.rs`, `src/innertube.rs`, `src/jsc.rs`, `src/ytdlp.rs`, `src/node.rs`)
- **Browse / Library / Actions (`src/ytmapi.rs`, `src/ytm.rs`):** Calls `music.youtube.com/youtubei/v1/*` as `WEB_REMIX`, scraping live `clientVersion` and `visitorData` (24h cache in `ytmapi.json`), enforcing Restricted Mode and `hl`/`gl` content locale, and retrying transient signed-in HTTP 403s with account rate-limit backoff.
- **Stream Resolution Cascade (`Backend::resolve` in `src/backend.rs`):**
  1. **Offline Downloads (`downloads::open`):** Plays local `.m4a`/`.webm` if already saved.
  2. **Signed-in Premium Web Client (`webmusic.rs` + `jsc.rs`):** Uses `WEB_REMIX` + embedded `rquickjs` (`0.14.0`) running yt-dlp's EJS solver (`assets/ejs/yt.solver.{lib,core}.min.js`) to deobfuscate `sig` and `n` parameters for 256 kbps Opus (`itag 774`) or AAC.
  3. **Anonymous `visionOS` InnerTube Client (`innertube.rs`):** Fast unciphered stream URLs (Opus `itag 251` ~130–160 kbps or AAC `140`/`139`) without needing a PO token. Automatically switches to `visionOS` HLS (`itag 234`) if YouTube enforces 1 MiB PO-token throttling on progressive URLs.
  4. **Album Song Lookup (`innertube::album_queue`):** Uses `ANDROID_VR` client to resolve clean album tracks instead of music videos.
  5. **Podcast RSS Feeds (`webmusic::Feed`):** Resolves direct external enclosure URLs for user-added RSS podcasts.
  6. **`yt-dlp` Fallback (`ytdlp.rs` + `node.rs`):** Auto-downloads `yt-dlp.exe` (SHA-256 verified from GitHub) plus `qjs.exe` / Node.js LTS (`nodejs.org`) for age-restricted tracks on non-Premium accounts or when `SafariHls` backup stream is enabled for VPN/bot-check scenarios.

---

## 6. Lyrics, Downloads, Themes & Integrations

| Feature Area | Modules | Implementation Details |
| :--- | :--- | :--- |
| **Lyrics & Translation** | `src/lyrics.rs`, `src/translate.rs`, `src/turnstile.rs`, `src/ui/karaoke.rs` | 15-provider priority cascade: Better Lyrics SSE API (requires Cloudflare Turnstile JWT via `--turnstile` WebView2), Unison, BiniLyrics, Portato, Musixmatch, LRCLib (SSE + direct `/api/search` fallback), Legato, YouTube Music plain lyrics. Translates/romanizes via Unison Translate with keyless Google Translate (`gtx` / `dict-chrome-ex`) fallback; cached in `translations/`. |
| **Offline Downloads** | `src/downloads.rs` | Saves raw YouTube AAC in `.m4a` (rewriting `dash` brand to `M4A `, fallback `.webm` if non-MP4), tagged via `mp4ameta` with title, artists, album, track number, explicit rating, cover art, and embedded synced LRC or plain lyrics. Indexed in `downloads.json` with optional per-album/playlist folders and auto-sync for kept playlists. |
| **Listen Together (Jam)** | `src/jam.rs`, `src/ui/jam.rs`, `server/` | WebSocket client (`tokio-tungstenite`) to Cloudflare Workers + Durable Objects relay (`wss://ytm-rs-jam.grapedjuice.workers.dev`, `YTM_JAM_SERVER` override). Up to 16 members; 6-char room codes; host sends queue + playback ticks; guests sync via `AudioCmd::SeekLive`. |
| **Spotify Transfer** | `src/transfer/mod.rs`, `src/transfer/spotify.rs`, `src/ui/transfer.rs` | Reads Spotify public playlists anonymously or private library/Liked Songs via WebView2 `sp_dc` cookie, using TOTP-gated web-player tokens (`spotify-secrets` + bundled fallback secret) and GraphQL persisted hashes. Matches tracks against YouTube Music (16 concurrent searches), queues doubtful matches for user review, and creates private playlists or likes songs with resumable disk checkpoints. |
| **Scrobbling & Discord** | `src/lastfm.rs`, `src/listenbrainz.rs`, `src/scrobble_store.rs`, `src/discord.rs` | Last.fm desktop auth + ListenBrainz token auth; scrobbles at 50% duration or 4 min (tracks >= 30 s) with offline disk queues (`lastfm_queue.json`, `listenbrainz_queue.json`). Discord Rich Presence IPC (`discord-rich-presence`) with configurable lines, timestamps, artist photo/app icon badge, and jam invite button. |
| **Song Recognition** | `src/recognize/*`, `src/ui/recognize.rs` | Captures system audio loopback (`cpal` WASAPI loopback on Windows), computes 16 kHz mono spectrogram peaks (`realfft`) in Shazam binary signature format (ported from SongRec), queries Shazam's match endpoint at 4s/8s/12s, and searches YouTube Music. |
| **Music Videos & Canvas** | `src/video.rs`, `src/canvas.rs` | H.264 fMP4 decoded on CPU with `openh264` synced to `AudioStatus` clock + ambient edge glow. Apple Music animated album covers fetched via `canvas.rs` and looped via `video::Loop`. |
| **SponsorBlock** | `src/sponsorblock.rs` | Prefix-hashed (`SHA-256` first 4 hex chars) lookup to `sponsor.ajay.app` for `music_offtopic`, `sponsor`, `selfpromo`, `interaction` skip segments matched against stream duration. |
| **Stream Deck Remote** | `src/remote.rs` | Opt-in localhost-only (`127.0.0.1:26540`) WebSocket server rejecting browser `Origin` headers; pushes playback `Snapshot` JSON and accepts transport/like/shuffle/repeat commands. |

---

## 7. Windows-Specific Functionality & Vendored Patches

### Windows Win32 / WinRT Integrations
- **Custom Titlebar & Win11 Snap Layouts (`src/ui/titlebar.rs`):** Subclasses HWND (`SetWindowSubclass`), uses `DwmExtendFrameIntoClientArea` for 1px bottom frame extension, handles `WM_NCCALCSIZE`, `WM_NCHITTEST` (`HTMAXBUTTON` for Win11 Snap Layouts on builds `>= 22000`), `WM_GETMINMAXINFO` / `WM_WINDOWPOSCHANGING` multi-monitor work-area clamping, and drops `WS_CAPTION` on Intel OpenGL drivers (`#196`) to avoid legacy frame artifacts.
- **Windows 11 Backdrop Materials (`src/backdrop.rs`):** Checks Windows build `>= 22621` via Registry (`CurrentBuildNumber`) and sets `DWMWA_SYSTEMBACKDROP_TYPE` (`Mica`, `MicaAlt`, `Acrylic`) + `DWMWA_USE_IMMERSIVE_DARK_MODE` (re-asserted on `WM_SETTINGCHANGE` and frame updates) when using OpenGL.
- **Borderless Fullscreen (`src/fullscreen.rs`):** Atomic style + `SetWindowPos` transition (1 px taller than monitor to prevent exclusive-fullscreen OpenGL flicker), `CreateRoundRectRgn` / `SetWindowRgn` clipping for the floating pill mini player, and `MonitorFromRect` multi-monitor validation.
- **Mini Player Keep-on-Top & Aspect Lock (`src/ui/mini.rs`):** Subclasses HWND to enforce `WM_SIZING` aspect ratio during Picture-in-Picture video resize and restores `HWND_TOPMOST` after Windows "Show desktop" minimizes it.
- **Taskbar Thumbnail Toolbar (`src/media/thumbbar.rs`) & SMTC (`src/media.rs`):** COM `ITaskbarList3` Prev / Play-Pause / Next buttons with custom 4x4 supersampled HICONs and `TaskbarButtonCreated` Explorer-restart recovery, paired with `souvlaki` Windows SMTC integration.
- **Toast Notifications (`src/notify.rs`):** WinRT `ToastNotificationManager` XML toasts (`<audio silent="true"/>`) using Start Menu shortcut AppUserModelID lookup (`FOLDERID_AppsFolder` COM enumeration). Disabled on portable runs without a Start Menu shortcut.
- **System Tray (`src/tray.rs`), Global Hotkeys (`src/hotkeys.rs`), Power Hold (`src/awake.rs`):** `tray-icon` Win32 message window + `GetDoubleClickTime()`, `global-hotkey` system shortcuts, `SetThreadExecutionState` (`ES_SYSTEM_REQUIRED` / `ES_DISPLAY_REQUIRED`) on dedicated worker thread.
- **App Icon Variants (`src/appicon.rs`):** Runtime `WM_SETICON` (`ICON_BIG`/`ICON_SMALL`) DPI-scaled switching across 10 bundled `.ico` variants and background `IShellLinkW` shortcut icon synchronization.
- **Single-Instance & Protocol (`src/deeplink.rs`):** Named pipe `\\.\pipe\ytm-rs-jam-<user>` and `HKCU\Software\Classes\ytm-rs` registry URI registration (installed release builds only).
- **System Proxy (`src/proxy.rs`):** Reads Windows `Internet Settings` (`ProxyEnable` / `ProxyServer` / `ProxyOverride`) from Registry when set to System.
- **Windows Manifest (`build.rs`):** Embeds `assets/icon/icon.ico` and requests Windows `SegmentHeap` via `winresource` to reduce resident memory after image/JSON bursts.

### Vendored Crate Patches (`[patch.crates-io]`)
1. `vendor/epaint`: Right-to-left text layout fix (`text_layout.rs` lines 620, 626, 1547) preserving RTL word/space ordering across font fallbacks.
2. `vendor/souvlaki`: Immediate MPRIS D-Bus property updates, `Shuffle`/`LoopStatus` support, `Seeked` signals, and `DesktopEntry` config (Linux).
3. `vendor/winit`: Windows modal size/move loop (`WM_ENTERSIZEMOVE..WM_EXITSIZEMOVE`) throttling (`IN_SIZE_MOVE` + `MOVE_PAINT_TIMER_ID` ~30 fps timer) so dragging/resizing doesn't freeze video/lyrics (`vendor/winit/src/platform_impl/windows/event_loop.rs` & `window_state.rs`), plus X11 scale/cursor/KWin fixes.

---

## 8. Installer & Portable Build Mechanisms

- **Inno Setup Installer (`installer/ytm-rs.iss`):** Targets Windows 10+ (`MinVersion=10.0`), per-user install by default (`PrivilegesRequired=lowest`, optional all-users elevation), installs `ytm-rs.exe`, `README.md`, `LICENSE`, registers `ytm-rs://` protocol under `HKA`, creates Start Menu shortcuts (`unins000.exe` marker used by `update::installed()`), optional desktop icon, and cleans up `%APPDATA%\ytm-rs\data\updates`. Supports both x64 and ARM64 (`/DArm64`).
- **Portable Build (`installer/portable.txt`):** ZIP archive containing `ytm-rs.exe`, `portable.txt`, `README.md`, `LICENSE`. Presence of `portable.txt` beside the exe directs all settings/cache to `<exe_dir>/data` and switches the self-updater to portable ZIP mode.
- **In-App Updater (`src/update.rs`):** Polls GitHub Releases API (`grapedjuice/ytm-rs`, stable or `-nightly.<date>` channel), verifies SHA-256 digests, downloads setup `.exe` or portable `.zip`, stages a copy of the exe as `updates/update.exe` (`--apply-update`), waits for main process exit, runs Inno Setup `/VERYSILENT` or swaps `ytm-rs.exe` via `.exe.old`/`.exe.new`, and relaunches.
- **CI/CD (`.github/workflows/release.yml`, `tests.yml`):** Automated multi-OS release pipeline on `v*` tags and nightly cron (`47 23 * * *` Central), verifying `Cargo.toml` version matches `installer/ytm-rs.iss` `#define AppVersion`.

---

## 9. Complete Dependency Inventory (`Cargo.toml` + `Cargo.lock`)

### Cross-Platform Dependencies

| Crate | `Cargo.toml` Spec | `Cargo.lock` Version | Purpose in `ytm-rs` |
| :--- | :--- | :--- | :--- |
| `anyhow` | `1.0.104` | `1.0.104` | Ergonomic error propagation and context across backend/audio |
| `base64` | `0.22.1` | `0.22.1` | Encoding/decoding JWTs (`canvas.rs`, `lyrics.rs`), AirPlay keys, Spotify tokens |
| `bytes` | `1.12.1` | `1.12.1` | Zero-copy byte buffers for HTTP stream blocks (`stream.rs`, `hls/transport.rs`) |
| `chacha20poly1305` | `0.10.1` | `0.10.1` | AirPlay 2 transient pairing & encrypted session frames (`airplay/pair.rs`, `ap2.rs`) |
| `crc32fast` | `1.5.2` | `1.5.2` | Shazam binary audio signature CRC32 checksum (`recognize/signature.rs`) |
| `crossbeam-channel` | `0.5.17` | `0.5.17` | Lock-free MPMC channels between UI, Backend, Audio, Media, Tray, and Hotkeys |
| `directories` | `6.0.0` | `6.0.0` | OS-standard user data & `Music` folder paths (`main.rs`, `downloads.rs`, `vault.rs`) |
| `discord-rich-presence` | `1.1.0` | `1.1.0` | Discord desktop IPC Rich Presence client (`discord.rs`) |
| `eframe` | `0.37` | `0.37.0` | Native window host + OpenGL (`glow`) / `wgpu` integration + persistence (`app.ron`) |
| `egui` | `0.37.0` | `0.37.0` | Immediate-mode 2D UI framework with `monochrome_emoji_fonts` |
| `egui_extras` | `0.37.0` | `0.37.0` | Image loader pipeline (`image` feature) for thumbnails and covers |
| `env_logger` | `0.11.11` | `0.11.11` | Configurable logging to stderr (debug) or rotated log files (release) |
| `fluent-templates` | `0.15.1` | `0.15.1` | Compile-time embedded Fluent localization across 21 locales (`locales/`, `i18n.rs`) |
| `futures-util` | `0.3.34` | `0.3.34` | Async stream combinators for WebSockets (`jam.rs`, `remote.rs`) and concurrent transfers |
| `getrandom` | `0.3.4` | `0.3.4` | Cryptographic randomness for AirPlay 2 pairing (`airplay/pair.rs`) |
| `global-hotkey` | `0.9` | `0.9.0` | System-wide media & recognition keyboard shortcuts (`hotkeys.rs`) |
| `hkdf` | `0.12.4` | `0.12.4` | Key derivation for AirPlay 2 HomeKit transient pairing (`airplay/pair.rs`) |
| `hmac` | `0.12.1` | `0.12.1` | Spotify TOTP token generation (`transfer/spotify.rs`) |
| `image` | `0.25.10` | `0.25.10` | JPEG/PNG/WebP decoding, resizing, cover processing (`art.rs`, `appicon.rs`) |
| `liblzma` | `0.4.9` | `0.4.9` | `.tar.xz` decompression for auto-downloading Node.js on Unix (`node.rs`) |
| `localzone` | `0.3.1` | `0.3.1` | Local IANA timezone detection for InnerTube API context (`ytmapi.rs`) |
| `log` | `0.4.34` | `0.4.34` | Logging facade across all modules |
| `md-5` | `0.10` | `0.10.6` | Last.fm API request signing (`lastfm.rs`) |
| `mdns-sd` | `0.22.0` | `0.22.0` | Local network `_raop._tcp.local.` mDNS discovery for AirPlay speakers (`airplay.rs`) |
| `memmap2` | `0.9.11` | `0.9.11` | Memory-mapped I/O support |
| `mp4ameta` | `0.13.0` | `0.13.0` | Reading/writing `.m4a` iTunes tags, cover art, explicit flag, and lyrics (`downloads.rs`) |
| `mpeg2ts-reader` | `0.18.2` | `0.18.2` | Demuxing ADTS AAC audio from Safari HLS MPEG-TS segments (`hls/transport.rs`) |
| `num-bigint` | `0.4.8` | `0.4.8` | 3072-bit SRP modular exponentiation for AirPlay 2 pairing (`airplay/pair.rs`) |
| `openh264` | `0.8` | `0.8.1` | CPU H.264 video decoding for music videos & Apple animated covers (`video.rs`) |
| `plist` | `1.10.4` | `1.10.4` | Binary plist encoding/decoding for AirPlay 2 RTSP/HTTP payloads (`airplay/ap2.rs`) |
| `raw-window-handle` | `0.6` | `0.6.2` | Extracting Win32 `HWND` (and macOS `ns_view`) from `eframe` (`main.rs`) |
| `realfft` | `3.5` | `3.5.1` | Real-to-complex FFT for Shazam song fingerprinting (`recognize/signature.rs`, `meter.rs`) |
| `reqwest` | `0.12` | `0.12.28` | Async HTTP client with TLS, gzip, JSON, and HTTP/HTTPS/SOCKS5 proxy support |
| `rfd` | `0.17.2` | `0.17.2` | Native OS file/folder picker dialogs (uploads, playlist cover, download folder) |
| `rodio` | `0.22.2` | `0.22.2` | Audio playback, mixer, and Symphonia AAC/MP4/MP3 decoding (`audio.rs`, `stream.rs`) |
| `roxmltree` | `0.21.1` | `0.21.1` | Parsing Apple-style TTML synced lyrics (`lyrics.rs`) |
| `rquickjs` | `0.14.0` | `0.14.0` | Embedded QuickJS runtime executing yt-dlp's EJS stream challenge solver (`jsc.rs`) |
| `rusty-opus` | `1.0.2` | `1.0.2` | Pure-Rust Opus decoder for YouTube itag 251 & 774 streams (`opus.rs`) |
| `serde` | `1.0.229` | `1.0.229` | Serialization/deserialization derives for settings, models, themes, and API payloads |
| `serde_json` | `1.0.151` | `1.0.151` | JSON parsing/serialization for InnerTube, lyrics, themes, Jam, Remote, Spotify |
| `sha1` | `0.10.7` | `0.10.7` | `SAPISIDHASH` computation (`webmusic.rs`) & macOS WKWebView store ID (`login.rs`) |
| `sha2` | `0.10.9` | `0.10.9` | SHA-256 verification for updates/yt-dlp/Node, SponsorBlock hash prefixes, AirPlay pair |
| `skrifa` | `0.44.0` | `0.44.0` | System font discovery/metrics (`theme.rs`) |
| `souvlaki` | `0.8.3` | `0.8.3` *(vendored)* | OS media transport controls (Windows SMTC, macOS Now Playing, Linux MPRIS) (`media.rs`) |
| `symphonia` | `0.5.5` | `0.5.5` | MKV/WebM container demuxing (`opus.rs`) and raw AAC frame decoding (`hls.rs`) |
| `sys-locale` | `0.3.2` | `0.3.2` | Detecting OS UI language on startup (`i18n.rs`) |
| `tao` | `0.37.1` | `0.37.1` | Windowing for child-process WebView2 login & Turnstile windows (`login.rs`, `turnstile.rs`) |
| `tar` | `0.4.46` | `0.4.46` | Extracting Node.js `.tar.xz` archives on Unix (`node.rs`) |
| `tokio` | `1.53.2` | `1.53.2` | Multi-threaded async runtime for networking, streaming, Jam, and Remote WS |
| `tokio-tungstenite` | `0.30.0` | `0.30.0` | TLS WebSocket client (Jam) and localhost WebSocket server (Stream Deck Remote) |
| `tray-icon` | `0.26.1` | `0.26.1` | System tray icon and native context menu (`tray.rs`) |
| `unicode-bidi` | `0.3` | `0.3.18` | Bidirectional text reordering for Arabic/Hebrew UI and lyrics (`bidi.rs`) |
| `unicode-normalization` | `0.1.26` | `0.1.26` | NFD diacritic stripping for Apple Canvas & track matching (`canvas.rs`, `transfer/`) |
| `unicode-segmentation` | `1.13.3` | `1.13.3` | Grapheme-cluster-safe truncation for tray menu song titles (`tray.rs`) |
| `url` | `2.5.8` | `2.5.8` | URL parsing, query extraction, and `file://` URI generation |
| `uuid` | `1.27` | `1.27.0` | UUID v4 generation for Shazam recognition requests (`recognize/shazam.rs`) |
| `wgpu` | `30.0.1` | `30.0.1` | Opt-in Vulkan (Windows/Linux) / Metal (macOS) GPU rendering backend (`renderer.rs`, `shader.rs`) |
| `wry` | `0.57.0` | `0.57.0` | System WebView wrapper (WebView2 on Windows) for Google/Spotify auth & Turnstile |
| `zip` | `9.8.0` | `9.8.0` | Unpacking portable update `.zip` (`update.rs`) and Node.js Windows `.zip` (`node.rs`) |

### Platform-Specific, Build, Dev & Vendored Crates

| Scope | Crate | Version | Purpose |
| :--- | :--- | :--- | :--- |
| `windows` | `keyring` | `3.6.3` | Windows Credential Manager (`windows-native`) for Google, Spotify, Last.fm, ListenBrainz, proxy secrets (`vault.rs`) |
| `windows` | `windows` | `0.62.2` | Direct Win32/WinRT/DWM/COM bindings (titlebar, Snap Layouts, Mica/Acrylic, SMTC ThumbBar, toasts, pipes, registry, crash filter, shortcuts, power) |
| `windows \| macos` | `cpal` | `0.18.2` | WASAPI loopback audio capture for Song Recognition (`recognize/capture.rs`) |
| `linux` | `keyring`, `gtk`, `dbus` | `3.6.3`, `0.18.2`, `0.9.12` | Secret Service, GTK tray thread, D-Bus sleep inhibit |
| `macos` | `keyring`, `objc2`, `objc2-app-kit`, `objc2-foundation` | `3.6.3`, `0.6.5`, `0.3.2`, `0.3.2` | Login Keychain and traffic-light titlebar inset |
| `unix` | `libc` | `0.2.190` | `mallopt`/`malloc_trim`, `access`, `kill`, `getuid` |
| `build` | `winresource` | `0.1.31` | Embeds `assets/icon/icon.ico` and `SegmentHeap` XML manifest into `.exe` (`build.rs`) |
| `dev` | `egui_system_font_provider` | `0.37.0` | Font provider used in UI/karaoke unit tests |
| `patch` | `epaint` *(vendored)* | `0.37.0` | RTL text shaping patch |
| `patch` | `winit` *(vendored)* | `0.30.13` | Windows `WM_ENTERSIZEMOVE` ~30 fps animation timer + X11 patches |
