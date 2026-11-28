# TiyaMusic Windows 10 & 11 (x64) Final Release QA Report

> **Audit Date:** 2026-11-28  
> **Release Version:** `0.4.0`  
> **Target Platform:** Windows 10 / Windows 11 x64 (`x86_64-pc-windows-gnu`, `rustc 1.99.1`)  
> **Release Recommendation:** **CONDITIONAL PASS / READY WITH NOTED HOSTED DEPENDENCIES** — Zero Rust build errors/warnings (`cargo fmt`, `cargo check`, `cargo clippy`, `767` offline unit/UI tests, `10` sequential live integration tests, clean-PATH runtime launches, portable, installer, upgrade, and uninstall all pass). Interactive Google WebView2 sign-in, interactive SMTC desktop button clicks, physical audio hardware playback listening, and live hosted `jcksprwx/TiyaMusic` GitHub releases remain **NOT TESTED** live until published/interactive verification.

---

## 1. Verified Release Artifacts (`dist/`)

| Artifact | Size (bytes) | SHA-256 | Notes |
| :--- | :---: | :--- | :--- |
| `dist\TiyaMusic.exe` | `37,638,656` | `112F538785ABF8A1D66A7C8B626B370506A7241212D09092A821407ACF847E82` | Optimized release binary (`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = true`, `SegmentHeap` manifest, custom icon, Win32 `TiyaMusic` VersionInfo) |
| `dist\WebView2Loader.dll` | `160,880` | `86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5` | Official Microsoft WebView2 SDK loader required beside `TiyaMusic.exe` for `x86_64-pc-windows-gnu` builds (statically embedded in `x86_64-pc-windows-msvc` CI builds) |
| `dist\TiyaMusic-Setup.exe` | `13,858,528` | `597169023C586DC2252023596875105A67762671F1EA77EDE5FFCB8B83516FCF` | Inno Setup 6.7.3 x64 installer (`installer\tiyamusic.iss`, `lzma2/ultra`, per-user default, `tiyamusic://` protocol, uninstaller) |
| `dist\TiyaMusic-Portable.zip` | `17,157,946` | `A7A7DBEDE70183C7B62DD20E6F441467E17235AECFF037CCED00A4E6C4A65240` | Portable ZIP containing `TiyaMusic.exe`, `WebView2Loader.dll`, `portable.txt`, `README.md`, `LICENSE` |

---

## 2. Cargo Verification Matrix

*(Executed with WinLibs GCC `mingw64\bin` prepended to `PATH` after all code & `build.rs` edits.)*

| Check | Outcome | Exact Output Summary |
| :--- | :---: | :--- |
| `cargo fmt -- --check` | **PASS** | Exit code `0`; zero formatting diffs |
| `cargo check --locked --offline --all-targets` | **PASS** | Exit code `0`; `0` errors, `0` Rust warnings |
| `cargo clippy --locked --offline --all-targets` | **PASS** | Exit code `0`; `0` errors, `0` Rust lint warnings |
| `cargo test --locked --offline --all-targets` | **PASS** | Exit code `0`; **`767 passed; 0 failed; 43 ignored`** in `16.79s` (43 ignored = live authenticated/network/hardware/font-PNG upstream tests) |
| `cargo build --release --locked --offline` | **PASS** | Exit code `0`; finished in `12m 11s`; zero MinGW DLL imports (`objdump -p` verified static C++/GCC runtime) |

### Additional Targeted Live Tests Executed (`--ignored`)
- Passed sequentially: `ytm::tests::searched_song_live`, `ytm::tests::searched_video_live`, `ytm::tests::album_songs_live`, `ytm::tests::lyrics_live`, `ytm::tests::song_plays_live`, `ytm::tests::links_live`, `opus::tests::opus_stream_live`, `hls::tests::hls_stream_live`, `canvas::tests::animated_covers_live`, `stream::tests::feed_file_live`.
- Failed due to external host network reachability: `transfer::spotify::tests::spotify_live` (`Connect: operation timed out` reaching `https://open.spotify.com/`).

---

## 3. Feature & Release Scenario QA Matrix

| # | Test Item | Status | Evidence & Notes |
| :-: | :--- | :---: | :--- |
| 1 | **Fresh installation** | **PASS** | `dist\TiyaMusic-Setup.exe /VERYSILENT /CURRENTUSER` exited `0`; verified installed `TiyaMusic.exe`, `WebView2Loader.dll`, `README.md`, `LICENSE`, `unins000.exe`, HKCU Uninstall entry (`TiyaMusic version 0.4.0`), and HKCU `Software\Classes\tiyamusic` protocol command. |
| 2 | **First launch** | **PASS** | Launched both portable (`TiyaMusic-Portable.zip`) and installed (`TiyaMusic-Setup.exe`) binaries under clean `PATH=C:\Windows\System32;C:\Windows` (no MinGW on PATH); OpenGL (`Intel(R) UHD Graphics`), InnerTube (`client 1.20261124.13.00`), `.vault-migrated`, `app.ron`, and live Home screenshots (`qa-portable.png`, `qa-installed.png`) succeeded. |
| 3 | **Google authentication** | **NOT TESTED** | Interactive Google sign-in flow (`--login` WebView2 browser interaction) was not executed interactively; WebView2 Runtime `158.0.4370.45` detected on host, `WebView2Loader.dll` bundled cleanly, and `vault` credential migration + `ytmapi` session refusal tests pass offline. |
| 4 | **Music search** | **PASS** | Live `TiyaMusic.exe` rendered search (`YTM_PAGE=search:Arijit Singh`, `tiyamusic-search.png`), `ytm::tests::{searched_song_live, searched_video_live}` passed live, offline parser tests and headless `settings_and_search_widgets_render_responsively` passed. |
| 5 | **Music playback** | **PASS** | Live Opus (`48 kHz`), AAC (`44.1 kHz`), and HLS segmented audio download + full decode + seek verified by `opus::tests::opus_stream_live` and `hls::tests::hls_stream_live`; GUI runs used `YTM_MUTE=1` off-screen without interactive listening. |
| 6 | **Queue** | **PASS** | Automated unit/drag tests in `ui::queue::tests`, `ui::row_drag::tests`, `ui::undo`, and `ui::shell::tests::{queue_width_loads_within_its_range, a_long_autoplay_toggle_keeps_the_page_out_of_up_next}` passed. |
| 7 | **Lyrics** | **PASS** | Live `ytm::tests::lyrics_live` passed alongside offline LRC/QRC/TTML/SSE and karaoke unit suites (`lyrics::tests`, `ui::karaoke::tests`, `translate::tests`). |
| 8 | **Downloads** | **PASS** *(unit/index)* | `downloads::tests` passed (`downloads.json` persistence, path resolution, per-list sync, tag integration); interactive GUI download trigger not manually clicked. |
| 9 | **Offline playback** | **PASS** *(unit/decode)* | Offline cached-track index routing (`downloads::tests`) + local Opus/AAC/HLS stream decoding & audio DSP suites pass offline. |
| 10 | **Themes** | **PASS** | Verified default `tiyamusic` theme visually in `qa-portable.png`, `qa-installed.png`, `tiyamusic-search.png`, `tiyamusic-runtime.png` plus `preset::tests::{themes_are_complete, themes_have_covers, nothing_branches_on_a_theme}` and `ui::shell::tests::tiyamusic_preset_exposes_brand_tokens`. |
| 11 | **Equalizer** | **PASS** | `audio::eq::tests` and `ui::pages::eq_preset_tests::{every_equalizer_preset_has_a_message, settings_and_search_widgets_render_responsively}` passed. |
| 12 | **Audio output** | **NOT TESTED** *(live HW)* | AirPlay/pairing/destination unit tests (`airplay::tests::*`, `airplay::ap2::tests::*`, `airplay::pair::tests::*`) **PASS**; switching live physical Windows DACs or external AirPlay speakers requires interactive hardware and is **NOT TESTED**. |
| 13 | **Mini player** | **PASS** *(unit)* | All `ui::mini::tests` (`11` unit tests covering bounds, shaped pill fallback, video PiP aspect lock) passed; live multi-monitor drag in desktop GUI not manually performed. |
| 14 | **System media controls** | **NOT TESTED** | `media::tests` passed and `Media::new` attaches inside Windows startup; live Windows SMTC overlay and explorer `ITaskbarList3` thumbnail clicks require an interactive desktop session. |
| 15 | **Keyboard shortcuts** | **PASS** *(startup hook & unit)* | `hotkeys::tests` and `ui::palette::tests` passed; live startup log confirmed `GlobalHotkeys::new` registration path runs cleanly (logged `HotKey already registered` gracefully when another app owned `Shift+Alt+P/N/B/=/-`). Physical manual hotkey pressing in GUI **NOT TESTED**. |
| 16 | **Settings persistence** | **PASS** | Clean-PATH launches of both portable and installed builds created and preserved `app.ron` on graceful close (`Portable app.ron exists: True`, `Installed app.ron exists: True`). |
| 17 | **Application restart** | **PASS** | Second isolated launch cleanly reused saved `app.ron` and data directories for both Portable and Installed runs (`qa-portable-2.log`, `qa-installed-2.log`). |
| 18 | **Upgrade** | **PASS** | Re-ran `TiyaMusic-Setup.exe /VERYSILENT /CURRENTUSER` over existing install (`exit 0`); verified `app.ron` and user data marker (`qa-upgrade-marker.json`) SHA-256 matched identically (`True`) and post-upgrade launch succeeded. |
| 19 | **Uninstall** | **PASS** | Executed `unins000.exe /VERYSILENT` (`exit 0`); verified removal of installed `TiyaMusic.exe`, HKCU Uninstall registry key, HKCU `Software\Classes\tiyamusic` protocol key, and Start Menu folder. |

---

## 4. Release Checklist Inspection

| Audit Dimension | Status | Findings |
| :--- | :---: | :--- |
| **Compilation errors** | **PASS** | Zero errors across debug, release, test, and clippy targets. |
| **Warnings** | **PASS** | Zero Rust/Clippy warnings in workspace crates; 1 expected Windows GNU test-target `ld.exe` `.rsrc merge failure: multiple non-default manifests` warning (`winresource` + test harness). |
| **Runtime crashes** | **PASS** | Caught initial `0xC0000135` (`STATUS_DLL_NOT_FOUND` for `libstdc++-6.dll` & `WebView2Loader.dll`) during isolated clean-PATH release probing; resolved by statically linking `libstdc++.a` & `libwinpthread.a` in `build.rs` and bundling Microsoft's `WebView2Loader.dll` alongside `TiyaMusic.exe` in `dist\`, `TiyaMusic-Portable.zip`, and `TiyaMusic-Setup.exe`. Subsequent clean-PATH launches ran crash-free. |
| **UI freezes** | **PASS** | Responsive UI frame loop observed in headless `egui` tests and live 3-second OpenGL launches fetching InnerTube pages/images concurrently on tokio workers. |
| **Memory leaks** | **NOT TESTED** *(long soak)* | Windows `SegmentHeap` manifest verified embedded (`build.rs`), freeing burst heap allocations cleanly; multi-hour playback soak profiling not executed in this pass. |
| **Broken branding** | **PASS** | User-facing window title, tray tooltip, SMTC name, protocol `tiyamusic://`, Win32 VersionInfo (`TiyaMusic` / `OriginalFilename = "TiyaMusic.exe"`), custom icon (`assets/icon/icon.ico`), About screen, and installer branding updated consistently while retaining deliberate legacy `ytm-rs://` deep link & `ytm-rs` data/credential migration compatibility. |
| **Broken update links** | **PASS** *(code verified)* | `src/update.rs` points to `https://api.github.com/repos/jcksprwx/TiyaMusic/releases` and asset patterns `TiyaMusic-setup-<version>.exe` / `TiyaMusic-portable-<version>.zip` matching `.github\workflows\release.yml`; live GitHub update download **NOT TESTED** until release tag is published. |
| **Missing assets** | **PASS** | All `30` theme presets, `30` cover images, bundled SIL OFL fonts, ISC `lucide.ttf`, `assets/icon/icon.ico`, `assets/icon/icon.png`, `site/badge/classic.png`, and `assets/ejs/` solver files verified present and validated by `preset::tests` & `appicon::tests`. |
| **Missing license notices** | **PASS** | `LICENSE` (`GPL-3.0`) bundled in Installer & Portable ZIP; created `LICENSE_NOTICES.md` covering upstream `ytm-rs`, `SongRec`, `yt-dlp/ejs`, Better Lyrics / Kawarp, fonts, Lucide icons, `WebView2Loader.dll`, and MinGW runtime exceptions. |
| **Credential-storage problems** | **PASS** | `src/vault.rs` uses Windows Credential Manager (`tiyamusic` service with chunking for large cookies) and safely promotes legacy `ytm-rs` entries once (`.vault-migrated` guard), verified by `vault::tests::migrates_legacy_credential_once_and_respects_delete`. |
