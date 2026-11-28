# TiyaMusic Feature Audit (Baseline: `ytm-rs` v0.4.0)

> **Baseline Audited:** [`grapedjuice/ytm-rs`](https://github.com/grapedjuice/ytm-rs) (`Cargo.toml` v0.4.0, `111` `.rs` files in `src/`, `30` presets in `assets/themes/presets/`, `21` locales in `locales/`)  
> **Target Platform:** Windows 10 and Windows 11 x64  
> **Verification Status:** `cargo check --locked --all-targets` passed (0 errors, 0 warnings); `cargo test --locked` passed (`761 passed; 0 failed; 43 ignored`).

---

## 1. Existing Feature Inventory & Source Locations

### 1.1 Core Playback & Audio Engine
| Feature | Status | Source Location(s) | Notes |
| :--- | :--- | :--- | :--- |
| Parallel HTTP range streaming buffer | Stable | `src/stream.rs` | `64 KiB` initial block + `256 KiB` blocks across 4 concurrent workers; sliding window at `>= 40 MiB`; auto-refreshes HTTP 403 URLs |
| Opus (WebM `itag 251`/`774`) decoding | Stable | `src/opus.rs`, `src/stream.rs` | `symphonia` MKV demuxer + `rusty-opus` (`48 kHz`), `80 ms` seek preroll, `DiscardPadding` trimming |
| AAC-LC (MP4 `itag 140`/`139`/`141`) & RSS MP3/M4A | Stable | `src/stream.rs` | `rodio::Decoder` + `Mp4Trim` `edts`/`elst` edit-list priming & padding trim |
| HLS packed ADTS & MPEG-TS AAC fallback | Stable | `src/hls.rs`, `src/hls/transport.rs` | `visionOS` HLS (`itag 234`) and `SafariHls` MPEG-TS backup (`mpeg2ts-reader` + Symphonia `AacDecoder`) |
| Gapless playback & crossfade | Stable | `src/audio.rs`, `src/ui/playback.rs` | Dual `rodio::Player` mixer, `GaplessGate`, configurable crossfade duration |
| 10-band Parametric/Graphic Equalizer | Stable | `src/audio/eq.rs`, `src/ui/pages.rs` | Biquad peaking filters (`31.25 Hz` – `16 kHz`), 10 presets + custom curve, live level-compensated sliders |
| Tempo & pitch transpose | Stable | `src/audio/tempo.rs`, `src/ui/shell.rs` | WSOLA time-stretch (`0.5x`–`2.0x`), independent pitch transpose (`±12` semitones), band-limited resampler |
| Spatial & loudness DSP | Stable | `src/audio.rs`, `src/audio/stereo.rs`, `src/audio/limiter.rs`, `src/audio/spectrum.rs` | Bauer binaural crossfeed (Off/Light/Medium/Strong), Mono toggle, L/R balance, loudness normalization glide, `-1 dBFS` (`0.891`) lookahead limiter, 24-band FFT spectrum |
| Output device selection & hot-swap | Stable | `src/audio.rs`, `src/ui/pages.rs` | `cpal` device enumeration + `DeviceLost` recovery |
| AirPlay / AirPlay 2 speaker casting | Stable | `src/airplay.rs`, `src/airplay/ap2.rs`, `src/airplay/pair.rs`, `src/destination.rs` | Opt-in mDNS discovery (`_raop._tcp.local.`), RAOP + AirPlay 2 transient HomeKit pairing (`SRP` + `ChaCha20-Poly1305`), ALAC/PCM RTP, 2 s latency compensation |

### 1.2 YouTube Music Auth, Catalogue & Stream Resolution
| Feature | Status | Source Location(s) | Notes |
| :--- | :--- | :--- | :--- |
| Google OAuth / WebView2 login & cookie extract | Stable | `src/login.rs`, `src/proxy.rs`, `src/main.rs` | Isolated `--login` WebView2 process (`tao` + `wry`); extracts `SAPISID` & session cookies; disables Chromium device-bound sessions |
| OS Credential Manager secret vault | Stable | `src/vault.rs` | Windows Credential Manager via `keyring`, chunking entries > `2560` bytes; stores Google, Spotify, Last.fm, ListenBrainz, and proxy secrets |
| InnerTube browse, search, library, radio | Stable | `src/ytmapi.rs`, `src/ytm.rs` | `WEB_REMIX` API client, 24h `ytmapi.json` cache, live `clientVersion`/`visitorData`, brand-channel switching (`X-Goog-PageId`), Restricted Mode, uploads management, playlists CRUD |
| Multi-tier stream resolver cascade | Stable | `src/backend.rs`, `src/webmusic.rs`, `src/innertube.rs`, `src/jsc.rs` | Offline file -> Signed-in `WEB_REMIX` + `rquickjs` EJS solver (`assets/ejs/yt.solver.*.min.js`) -> `visionOS` -> `visionOS` HLS -> `ANDROID_VR` album swap -> RSS `Feed` |
| `yt-dlp` & JS runtime fallback | Stable | `src/ytdlp.rs`, `src/node.rs`, `src/backend.rs` | Auto-downloads SHA-256-verified `yt-dlp.exe` and `qjs.exe` / Node.js LTS for non-Premium / age-restricted / `SafariHls` VPN fallback |
| RSS Podcasts & local audio uploads | Stable | `src/webmusic.rs`, `src/ui/account.rs`, `src/ytm.rs`, `src/ui/resume.rs` | External RSS feed subscriptions, long-track resume memory, upload `mp3`/`m4a`/`flac`/`ogg`/`wma` to YTM cloud library |

### 1.3 User Interface, Lyrics, Video & Visual Engine
| Feature | Status | Source Location(s) | Notes |
| :--- | :--- | :--- | :--- |
| Native `eframe`/`egui` chrome & navigation | Stable | `src/ui/mod.rs`, `src/ui/shell.rs`, `src/ui/pages.rs`, `src/ui/widgets.rs` | Collapsible sidebar / icon rail, floating or docked player bar, Home/Explore/Mood/Library/Search/Album/Playlist/Artist views, AccessKit labels |
| Custom frameless titlebar & Win11 Snap Layouts | Stable | `src/ui/titlebar.rs` | Curved notch or classic buttons, `WM_NCHITTEST` `HTMAXBUTTON` Win11 Snap Layouts, multi-monitor work-area clamp, Intel OGL `WS_CAPTION` workaround |
| GPU Kawarp shader & frosted glass | Stable | `src/shader.rs`, `src/art.rs`, `src/renderer.rs` | Ported Better Lyrics Kawarp shader in GLSL (`glow` default) & WGSL (`wgpu` Vulkan/Metal); OGL-only screen-region frosted glass |
| Windows 11 Mica / MicaAlt / Acrylic backdrops | Platform-gated | `src/backdrop.rs`, `src/main.rs` | Works on Windows 11 22H2+ (`build >= 22621`) with OpenGL (`glow`); forces `Backdrop::None` under `wgpu` |
| Word-synced Karaoke lyrics, romanization & translation | Stable | `src/ui/karaoke.rs`, `src/lyrics.rs`, `src/translate.rs`, `src/ui/lyric_prefs.rs` | 15-provider cascade (Better Lyrics SSE + Unison + BiniLyrics + Portato + Musixmatch + LRCLib + Legato + YTM), word bounce/glow/wave, dual-singer alignment, Unison/Google Translate |
| Music Videos, Picture-in-Picture & Apple Canvas | Stable | `src/video.rs`, `src/canvas.rs`, `src/ui/nowplaying.rs`, `src/ui/mini.rs` | CPU `openh264` fMP4 decoding, A/V sync, ambient edge glow, `WM_SIZING` aspect-locked PiP, looping animated album art |
| Mini Player Strip & Experimental Pill | Partial / Experimental | `src/ui/mini.rs`, `src/fullscreen.rs` | Resizable strip (`Ctrl+M`) on all renderers; shaped pill + expandable lyrics card requires OpenGL + Windows (`CARD = cfg!(windows)`) |
| Theme Presets (`30`) & dynamic `wallust`/`pywal` | Stable | `src/preset.rs`, `src/theme.rs`, `build.rs`, `assets/themes/` | 3 native (`ytm-rs`, `classic`, `fluent`) + 27 Better Lyrics community themes + live `theme.conf`/`accent.txt` reload |
| Command Palette (`Ctrl+K`), Smart Shuffle, A-B Loop | Stable | `src/ui/palette.rs`, `src/ui/shuffle.rs`, `src/ui/ab_loop.rs`, `src/ui/find.rs`, `src/ui/row_drag.rs` | Instant palette search, dithered artist-spread shuffle, Smart Shuffle radio top-up, seekbar right-click A-B loop, drag-and-drop row reorder |
| Borderless Fullscreen, Sleep/Display Hold, 21 Locales | Stable | `src/fullscreen.rs`, `src/awake.rs`, `src/i18n.rs`, `src/bidi.rs`, `locales/` | 1 px tall borderless GL flicker workaround, `SetThreadExecutionState`, 21 Fluent languages, RTL text shaping via vendored `epaint` |
| Offline Downloads & Auto-Sync | Stable | `src/downloads.rs`, `src/ui/dialogs.rs` | Saves `.m4a`/`.webm` with `mp4ameta` tags, artwork, and synced lyrics; keeps saved playlists synced; custom folder + concurrency settings |

### 1.4 Social, Integrations & Windows Shell
| Feature | Status | Source Location(s) | Notes |
| :--- | :--- | :--- | :--- |
| Windows SMTC & Taskbar Thumbnail Toolbar | Stable | `src/media.rs`, `src/media/thumbbar.rs` | `souvlaki` SMTC + COM `ITaskbarList3` Prev/Play-Pause/Next buttons with Explorer restart recovery |
| System Tray, Global Hotkeys & App Icon Switcher | Stable | `src/tray.rs`, `src/hotkeys.rs`, `src/appicon.rs` | Tray context menu, grapheme-safe title truncation, global media shortcuts, runtime `WM_SETICON` across 10 icon variants |
| Windows Toast Notifications | Platform-gated | `src/notify.rs` | WinRT XML toasts (`<audio silent="true"/>`) resolved from Start Menu shortcut (`FOLDERID_AppsFolder`) |
| Deep Links (`ytm-rs://`) & Single-Instance Pipe | Platform-gated | `src/deeplink.rs` | Named pipe `\\.\pipe\ytm-rs-jam-<user>`; URI protocol registration runs only on installed non-debug builds |
| Listen Together (Jam) | Stable | `src/jam.rs`, `src/ui/jam.rs`, `server/` | Up to 16 listeners over WebSocket (`Cloudflare Workers + Durable Objects`), 6-char room codes, `350 ms` drift resync |
| Spotify Playlist & Library Transfer | Stable | `src/transfer/mod.rs`, `src/transfer/spotify.rs`, `src/ui/transfer.rs` | Public playlists or private library (`sp_dc` WebView2 login), TOTP web tokens, 16x YTM matcher, doubtful-match review UI, resumable checkpoints |
| Scrobbling (Last.fm & ListenBrainz) & Discord RPC | Stable | `src/lastfm.rs`, `src/listenbrainz.rs`, `src/scrobble_store.rs`, `src/discord.rs` | Offline disk retry queues, configurable Discord Rich Presence status lines/badges + Jam invite button |
| Song Recognition (Shazam-compatible) | Experimental | `src/recognize/*`, `src/ui/recognize.rs` | WASAPI system audio loopback (`cpal`), `realfft` binary signature, unofficial Shazam endpoint at 4s/8s/12s |
| SponsorBlock & Stream Deck Remote WS | Stable | `src/sponsorblock.rs`, `src/remote.rs` | Prefix-hashed `sponsor.ajay.app` skip segments; localhost-only (`127.0.0.1:26540`) WebSocket rejecting browser `Origin` headers |
| In-App Updater (Stable & Nightly) | Conditional | `src/update.rs`, `src/ui/notes.rs` | SHA-256 verified GitHub release download + `updates/update.exe --apply-update` silent Inno Setup or portable ZIP swap |

---

## 2. Broken, Experimental, Incomplete, or Platform-Gated Items

These items were verified directly in the inspected baseline source code and local test/check runs:

1. **Default Windows GNU `PATH` Link Failure (`lld` vs WinLibs GCC):**
   - Running `cargo check` with the host's default `PATH` fails linking build scripts (`quote`, `serde`, `proc-macro2`, `thiserror`, `libm`) with `lld: error: unable to find library -lgcc_eh` and `-lgcc` because `llvm-mingw-20261020-ucrt-x86_64\bin` precedes WinLibs `mingw64\bin` on `PATH` and `x86_64-pc-windows-gnu` is active without MSVC Build Tools installed. Prepending WinLibs `mingw64\bin` fixes both `cargo check` and `cargo test`.
2. **Incomplete Audio Casting Destinations (`src/destination.rs`):**
   - `Kind::ALL` contains only `[Self::AirPlay]`. The module comment explicitly states `"AirPlay for now; Sonos and Chromecast to come"` and `"For now a group is always one speaker"`.
3. **Experimental Song Recognition (`src/recognize/mod.rs`, `README.md`):**
   - Marked `"Experimental: Shazam's endpoint is unofficial."` Can fail if Shazam changes its unauthenticated endpoint or if loopback audio capture is unavailable/silent.
4. **Experimental Floating Pill Mini Player (`src/ui/mini.rs`, `README.md`):**
   - Marked `"experimental pill"`; requires OpenGL (`Renderer::Glow`). Under `wgpu` (`Vulkan`), `mini::init_pill` disables pill mode and falls back to the horizontal strip. Expandable lyrics card (`CARD = cfg!(windows)`) is Windows-only.
5. **Windows Backdrop Effects Require OpenGL + Win11 22H2+ (`src/backdrop.rs`):**
   - `Mica`, `MicaAlt`, and `Acrylic` require `windows_build() >= 22621` and `Renderer::Glow`; `wgpu` forces `Backdrop::None` (`"Mica / Acrylic need OpenGL, which isn't used under wgpu"`).
6. **Portable Mode Limitations (`src/notify.rs`, `src/deeplink.rs`):**
   - Windows Toast Notifications (`src/notify.rs`) look up the Start Menu shortcut in `FOLDERID_AppsFolder` and are disabled when running portable without an installed shortcut.
   - `ytm-rs://` Windows Registry protocol registration (`src/deeplink.rs`) only executes when `update::installed() && !cfg!(debug_assertions)`.
7. **HE-AAC HLS (`itag 233`) Unsupported (`src/hls.rs`):**
   - Symphonia's AAC decoder lacks Spectral Band Replication (SBR), so `ytm-rs` avoids `itag 233` and relies on AAC-LC (`itag 234`).
8. **Authenticated SOCKS5 Proxies Unsupported (`src/proxy.rs`):**
   - Reports an explicit error (`"the SOCKS proxy wants a sign-in ytm-rs doesn't support"`) when credentials are set on a SOCKS proxy.
9. **Better Lyrics Turnstile Interactive Gate (`src/lyrics.rs`, `src/turnstile.rs`):**
   - Better Lyrics' SSE endpoint requires a Cloudflare Turnstile JWT solved via WebView2 (`--turnstile`, `GIVE_UP_AFTER = 120s`). Declining or timing out bypasses Better Lyrics SSE and falls back to Unison/LRCLib/YT Music lyrics.
10. **Non-Premium Signed-In Web Streaming Throttle (`src/webmusic.rs`, `src/ytdlp.rs`):**
    - Signed-in non-Premium accounts encounter YouTube's 1 MiB cutoff without a PO token on native `WEB_REMIX` progressive streams and must fall back to anonymous `visionOS` streams or `yt-dlp.exe` + `qjs.exe`/Node.js.
11. **Dev Build Self-Updater Guard (`src/update.rs`):**
    - In-app update checks do not apply unless running an installed or portable build, or with `YTM_UPDATE_FORCE=1`.

---

## 3. Baseline Verification Results

### 3.1 `cargo check --locked --all-targets`
- **Environment:** WinLibs `mingw64\bin` prepended to `$env:PATH`, active toolchain `stable-x86_64-pc-windows-gnu` (`rustc 1.99.1`)
- **Result:** Exited `0` in `7m 34s` — **0 errors, 0 warnings**

### 3.2 `cargo test --locked`
- **Environment:** WinLibs `mingw64\bin` prepended to `$env:PATH`, active toolchain `stable-x86_64-pc-windows-gnu` (`rustc 1.99.1`)
- **Result:** Exited `0` — **`761 passed; 0 failed; 43 ignored; 0 measured; 0 filtered out; finished in 25.82s`**
- **Ignored (`#[ignore]`) Test Breakdown (`43` tests — intentionally gated for live network, OS hardware, visual PNG inspection, or stress runs):**
  - Live YouTube / InnerTube / Stream / Video / Canvas network tests (`16`): `ytm::tests::{album_songs_live, channels_live, links_live, lyrics_live, searched_song_live, searched_video_live, song_plays_live}`, `ytm::podcast_tests::podcasts_live`, `backend::resolve_tests::rss_episode_live`, `hls::tests::{hls_stream_live, safari_hls_stream_live}`, `opus::tests::opus_stream_live`, `stream::tests::feed_file_live`, `video::tests::{clip_order_live, clip_timing_live}`, `canvas::tests::animated_covers_live`
  - Live Spotify & Transfer tests (`13`): `transfer::live::{artist_thumbs_live, bulk_live, liked_menu_live, liked_music_live, match_speed_live, matching_live, refusals_live, removal_methods_live, session_live, unlike_all_live, unlike_lag_live}`, `transfer::spotify::{library_live::library_live, tests::spotify_live}`
  - Tool downloader tests (`3`): `node::tests::{node_downloads_unpack, node_fetch_into_the_data_folder}`, `ytdlp::tests::ytdlp_and_quickjs_fetch`
  - Audio hardware / AirPlay / Recognition tests (`5`): `airplay::tests::airplay_tone`, `opus::tests::opus_then_aac_rate`, `recognize::capture::tests::records`, `recognize::tests::{listen_live, shazam_live}`
  - Karaoke font/PNG visual & script coverage tests (`5`): `ui::karaoke::tests::{devanagari_png, paging_before_after_png, rtl_before_after_png, rtl_word_positions, system_fonts_cover_scripts_the_list_lacks}`
  - Credential Manager stress test (`1`): `vault::stress::parallel_stress`
