# TiyaMusic Branding & Premium Redesign Plan

> **Baseline:** `ytm-rs` v0.4.0 (`grapedjuice/ytm-rs`, `GPL-3.0-only`)  
> **Target:** TiyaMusic on Windows 10 and Windows 11 x64  
> **Principle:** Rebrand and elevate the visual identity & UX without rewriting the proven native playback, InnerTube, lyrics, or OS integration engines.

---

## 1. Identity & Naming Decisions

| Attribute | Current (`ytm-rs`) | Target (`TiyaMusic`) | Notes |
| :--- | :--- | :--- | :--- |
| **Display Name** | `ytm-rs` / `YT Music` | `TiyaMusic` | Window title fallback, About/Sign-off, tray tooltip, SMTC `display_name`, installer |
| **Package / Binary Name** | `ytm-rs` (`ytm-rs.exe`) | `tiyamusic` (`TiyaMusic.exe` or `tiyamusic.exe`) | `Cargo.toml` `[package].name` + optional `[[bin]]` name |
| **App ID / Protocol Scheme** | `ytm-rs` / `ytm-rs://` | `tiyamusic` / `tiyamusic://` | Viewport `app_id`, Windows Registry URI scheme, `notify.rs` launch URI, `deeplink.rs` |
| **Windows Named Pipe** | `\\.\pipe\ytm-rs-jam-<user>` | `\\.\pipe\tiyamusic-jam-<user>` | Prevents single-instance collision with upstream `ytm-rs` |
| **Windows Credential Vault** | `SERVICE = "ytm-rs"` | `SERVICE = "tiyamusic"` | Isolates Google, Spotify, Last.fm, ListenBrainz, and proxy credentials |
| **Data & Downloads Folders** | `%APPDATA%\ytm-rs`, `Music\ytm-rs` | `%APPDATA%\TiyaMusic`, `Music\TiyaMusic` | `directories::ProjectDirs` & `downloads::default_folder()` |
| **Default Theme Preset ID** | `"ytm-rs"` (`ytm-rs.json`) | `"tiyamusic"` (`tiyamusic.json`) | Keep fallback alias or migrate `"ytm-rs"` -> `"tiyamusic"` cleanly |
| **Inno Setup `AppId`** | `{6E0B7C4A-2D1F-4C8E-9B3A-7F5D1E2A9C40}` | **New GUID** | Must generate a fresh GUID so TiyaMusic installs alongside `ytm-rs` cleanly |
| **License** | `GPL-3.0-only` | `GPL-3.0-only` | **Mandatory preservation** per GPLv3 & upstream `SongRec` / `ytm-rs` terms |

---

## 2. Files Requiring Branding Changes

### 2.1 Core Manifest, Build & Packaging
- `Cargo.toml`: `name`, `repository`, `description` (keep `license = "GPL-3.0-only"`, `edition = "2024"`).
- `installer/ytm-rs.iss` (rename/replace with `installer/tiyamusic.iss`):
  - `#define AppName`, `#define AppExe`, **new `AppId` GUID**, `AppPublisher`, `AppPublisherURL`, `AppSupportURL`, `OutputBaseFilename`, `[Registry]` `tiyamusic://` protocol keys, `[UninstallDelete]` paths, `[Messages]` ARM64/x64 text.
- `installer/portable.txt`: Update text from `ytm-rs` / `ytm-rs.exe` / `%APPDATA%\ytm-rs` to `TiyaMusic`.
- `.github/workflows/release.yml` & `.github/workflows/tests.yml`: Update Windows artifact names (`TiyaMusic-setup-...`, `TiyaMusic-portable-...`), `iss` path, and `YTM_VERSION` / `TIYA_VERSION` if renamed (or retain `YTM_*` env compatibility).
- `README.md`, `PRIVACY.md`, `SECURITY.md`, `CONTRIBUTING.md`, `TRANSLATING.md`: Rebrand product docs, update repository links, and explicitly credit `grapedjuice/ytm-rs` as upstream.

### 2.2 Application Core & Windows OS Integration (`src/`)
- `src/main.rs`:
  - `.with_title("TiyaMusic")`, `.with_app_id("tiyamusic")`, `eframe::run_native("TiyaMusic", ...)`
  - Log filenames (`tiyamusic.log`, `tiyamusic.prev.log`)
  - `ProjectDirs::from("", "", "TiyaMusic")`
- `src/vault.rs`:
  - `const SERVICE: &str = "tiyamusic";`
  - `ProjectDirs::from("", "", "TiyaMusic")`
- `src/deeplink.rs`:
  - Protocol scheme `tiyamusic://jam/<CODE>`, share domain, `pipe_name()` (`\\.\pipe\tiyamusic-jam-...`), registry subkey `Software\Classes\tiyamusic`, `runtime_dir` fallback.
- `src/notify.rs`:
  - Launch URI `tiyamusic://show` (and unit tests).
- `src/downloads.rs`:
  - `default_folder()` -> `Music\TiyaMusic`.
- `src/tray.rs`:
  - `tooltip()` default `"TiyaMusic"` instead of `"YT Music"` (plus unit tests).
- `src/media.rs`:
  - `PlatformConfig { display_name: "TiyaMusic", dbus_name: "tiyamusic", desktop_entry: Some("tiyamusic"), hwnd }`.
- `src/ui/mod.rs` & `src/ui/integrations.rs`:
  - `window_title` fallback `"TiyaMusic"` instead of `"YT Music"` (plus unit tests).
- `src/ui/mini.rs`:
  - `RegisterWindowMessageW(w!("tiyamusic mini player restore"))`.
- `src/ui/shell.rs`:
  - Sidebar brand header logo (currently red circle + `"Music"` text when `logo_text` is empty), and update card label (`format!("TiyaMusic {v}")`).
- `src/ui/pages.rs` & `src/ui/notes.rs`:
  - `settings_about` (`TiyaMusic <ver>`), `settings_sign_off` (`TiyaMusic`), `notes::dialog` header (`TiyaMusic <ver>`), and GitHub links.
- `src/theme.rs`:
  - `theme_template()` header comment (`# TiyaMusic colours`).
- `src/preset.rs`:
  - `DEFAULT_ID` -> `"tiyamusic"` (with graceful fallback if an existing profile saved `"ytm-rs"`).

### 2.3 External Service Identifiers, Relay & Updater (`src/`)
- `src/update.rs`:
  - `ALL_RELEASES`, `BY_TAG`, `RELEASES` GitHub repo URLs -> TiyaMusic repository.
  - `asset_name()` -> `TiyaMusic-setup-<ver>.exe` / `TiyaMusic-portable-<ver>.zip`.
- `src/discord.rs`:
  - `CLIENT_ID` (register a new TiyaMusic Discord Developer Application ID), `APP_NAME` (`"TiyaMusic"`), `ICON` URL.
- `src/jam.rs` & `server/`:
  - Deploy TiyaMusic's own Cloudflare Worker (`server/wrangler.jsonc`, `server/Cargo.toml`, `server/src/lib.rs`) and update `jam::SERVER` + `jam::share_link()`.
- `src/appicon.rs`:
  - `BADGE_BASE` URL (if hosting TiyaMusic badges) and rebranded icon variants.
- `src/lastfm.rs`, `src/listenbrainz.rs`, `src/lyrics.rs`, `src/airplay.rs`, `src/proxy.rs`, `src/ytdlp.rs`, `src/renderer.rs`:
  - `User-Agent` strings (`TiyaMusic/<version>`), ListenBrainz `media_player` / `submission_client`, AirPlay `User-Agent`, `proxy.rs` test username, and test temp folder names.

### 2.4 Assets, Themes & Localization (`assets/`, `locales/`, `site/`)
- `assets/icon/icon.ico`, `assets/icon/icon.png`, `assets/icon/variants/*`: Replace primary TiyaMusic app icon & icon variants (retain `"official"` YT Music option only if desired, or replace with TiyaMusic variants).
- `assets/themes/presets/ytm-rs.json`, `classic.json`, `fluent.json` + `assets/themes/covers/ytm-rs.jpg`:
  - Introduce `tiyamusic.json` (the flagship TiyaMusic premium default theme) and update `creators`/`source` on native presets.
- `locales/*/{jam,settings,settings-extra,window}.ftl` (all 21 locales):
  - Replace user-visible `"ytm-rs"` and `"YT Music"` app-name occurrences with `"TiyaMusic"` (preserving `"YouTube Music"` when referring to Google's upstream streaming service).
- `site/`: Rebrand landing & `/jam/` invite redirect page if hosting a web companion.

---

## 3. Files That Must Remain Untouched

### 3.1 Legal, Licensing & Attribution
- `LICENSE`: Must remain unmodified GNU GPL v3.0.
- `assets/fonts/LICENSE-*.txt` & `assets/fonts/*.ttf`: SIL OFL 1.1 / ISC font licenses and font binaries must remain intact.
- Community theme attribution in `assets/themes/presets/*.json` (27 Better Lyrics community themes — keep `creators`, `source`, and theme behavior intact; do not strip creator credits).

### 3.2 Core Protocol, DSP & Parser Modules (Do Not Rewrite)
- **YouTube Music InnerTube & Stream Decoding:**
  - `src/ytmapi.rs` & `src/ytm.rs` (note: test fixtures containing `"title": "YT Music"` reflect Google's InnerTube JSON response and must NOT be changed)
  - `src/innertube.rs`, `src/webmusic.rs`, `src/jsc.rs`, `assets/ejs/yt.solver.{core,lib}.min.js`
  - `src/ytdlp.rs` & `src/node.rs` (except test temp dir / UA string if touched at all)
  - `src/stream.rs`, `src/opus.rs`, `src/hls.rs`, `src/hls/transport.rs`
- **Audio DSP & Output Engine:**
  - `src/audio.rs`, `src/audio/eq.rs`, `src/audio/limiter.rs`, `src/audio/spectrum.rs`, `src/audio/stereo.rs`, `src/audio/tempo.rs`
  - `src/destination.rs`, `src/airplay/ap2.rs`, `src/airplay/pair.rs`
- **Video & Third-Party Service Protocols:**
  - `src/video.rs`, `src/canvas.rs`
  - `src/lyrics.rs` (parsers/providers; only `USER_AGENT` header needs branding), `src/translate.rs`, `src/turnstile.rs`
  - `src/sponsorblock.rs`, `src/transfer/mod.rs`, `src/transfer/spotify.rs`
  - `src/recognize/signature.rs`, `src/recognize/shazam.rs`, `src/recognize/meter.rs`, `src/recognize/mod.rs`
  - `src/scrobble_store.rs`, `src/scrobble_tests.rs`, `src/model.rs`, `src/art.rs`, `src/bidi.rs`, `src/cache.rs`, `src/images.rs`, `src/locale.rs`
- **Vendored Upstream Patches:**
  - `vendor/epaint/*`, `vendor/souvlaki/*`, `vendor/winit/*` (keep patches intact; comments referencing `ytm-rs` are harmless internal notes).

---

## 4. Premium Redesign Direction (Non-Rewrite)

Because the underlying `preset.rs` + `theme.rs` + `shader.rs` + `backdrop.rs` + `shell.rs` + `nowplaying.rs` architecture is already declarative and data-driven, TiyaMusic's premium Windows 10/11 redesign can be achieved cleanly by:

1. **Flagship `tiyamusic` Theme Preset:** Craft a bespoke default preset (`assets/themes/presets/tiyamusic.json`) with refined typography hierarchy, balanced glass surfaces, subtle edge strokes, elevated floating player bar, and smooth Kawarp album-art ambience.
2. **Branded Chrome & Vector Logo (`src/ui/shell.rs`, `assets/icon/`):** Replace the generic red circle + `"Music"` header mark with a custom vector/rendered TiyaMusic monogram & wordmark in the sidebar header and About view.
3. **Windows 11 Native Polish (`src/backdrop.rs`, `src/ui/titlebar.rs`):** Elevate Mica / Acrylic surface contrast, crisp 1px hairline borders on Win11 rounded corners, and refined notch/classic window control proportions.
4. **Now Playing & Mini Player Craft (`src/ui/nowplaying.rs`, `src/ui/mini.rs`):** Keep the proven `karaoke.rs` word-by-word engine and upgrade visual spacing, artwork shadows, and player bar micro-interactions via theme tokens and targeted `shell.rs` / `nowplaying.rs` layout polish.
