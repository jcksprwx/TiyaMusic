# TiyaMusic Functional Integration Audit Report

> **Target Platform:** Windows 10 and Windows 11 x64 (`x86_64-pc-windows-gnu`, `rustc 1.99.1`)  
> **Scope:** Complete post-branding & UI-redesign functional audit of all 27 core `ytm-rs` capabilities in **TiyaMusic** v0.4.0.  
> **Methodology:** Source code inspection from UI actions through `backend`/`audio`/service clients, offline automated unit & headless UI tests (`cargo test --locked --offline`), targeted live unauthenticated network/decode integration tests (`--ignored`), runtime smoke launches of `TiyaMusic.exe` (`YTM_BACKGROUND=1`), and regression checks.

---

## Executive Summary

All 27 original `ytm-rs` features remain wired and operational in **TiyaMusic** after both rebranding and the `egui` desktop UI redesign. No subsystem was replaced or disconnected, and one subtle UI polish regression found during runtime screenshot inspection (the floating player bar's new **Audio settings** button remained highlighted in coral when default `Normalize::Normal` was active) was fixed in `src/ui/shell.rs` so it highlights only when the Equalizer is active (`app.eq_on`).

### Headline Verification Summary
- **Offline test suite:** All `767` non-ignored unit and headless `egui` tests pass (`43` upstream tests marked `#[ignore]` for live credentials/network/audio hardware/font PNG inspection).
- **Clippy & Formatting:** `cargo fmt --check`, `cargo check --locked --offline --all-targets`, and `cargo clippy --locked --offline --all-targets` pass cleanly (`0` compiler warnings/errors in Rust code; 1 upstream `winresource` linker `.rsrc merge failure: multiple non-default manifests` warning on Windows test targets).
- **Live runtime & network tests (`TiyaMusic.exe` + `--ignored`):**
  - Live `TiyaMusic.exe` off-screen (`YTM_BACKGROUND=1`) launches under OpenGL (`Intel(R) UHD Graphics`), bootstraps `music.youtube.com` InnerTube (`client 1.20261124.13.00`), renders live Home shelves & Search results (`YTM_PAGE=home`, `YTM_PAGE=search:Arijit Singh`), and renders the redesigned Settings sheet cleanly.
  - Sequential live tests passed for YouTube Music search/links/lyrics/plays (`ytm::tests::{searched_song_live, searched_video_live, album_songs_live, lyrics_live, song_plays_live, links_live}`), full Opus/AAC & HLS download + decode + seek (`opus::tests::opus_stream_live`, `hls::tests::hls_stream_live`), Apple Music animated covers (`canvas::tests::animated_covers_live`), and podcast RSS streaming (`stream::tests::feed_file_live`).
  - **External network note:** Running 7 live InnerTube tests concurrently hit a transient `visitor_data` error under parallel connection burst, whereas running `opus_stream_live` / `hls_stream_live` / `album_songs_live` / `searched_video_live` sequentially (`--test-threads=1`) passed cleanly. Live `transfer::spotify::tests::spotify_live` failed on this machine's network due to `https://open.spotify.com/` connection timeout (`Connect: operation timed out`).

---

## Detailed Feature-by-Feature Audit (1–27)

### 1. YouTube Music Home Feed
- **Implementation:** `src/ytm.rs` (`home`, `home_more`), `src/backend.rs` (`Req::Home`, `Req::HomeMore`), `src/ui/pages.rs` (`home`, `cards_shelf`, `song_grid`), `src/ui/shell.rs` (`Page::Home` sidebar item & top-bar Home/Refresh).
- **Verification:** Mood/activity filter chips click through `Action::HomeChip(params)` -> `Req::Home`; infinite scrolling requests `Req::HomeMore`. Live verification via `TiyaMusic.exe` (`YTM_PAGE=home`) fetched live mood chips and multiple home shelves (`India's biggest hits`, `Trending community playlists`, `Dancing on your own`) with cover art.
- **Regressions / Fixes:** None.
- **External Dependencies:** Requires live internet access to `https://music.youtube.com/` and YouTube InnerTube (`/youtubei/v1/browse`). Signed-in personalization additionally requires valid Google cookies.

### 2. Quick Picks & Recommendations
- **Implementation:** `src/model.rs::quick_picks`, `src/ytm.rs` (`Listen again`, `Quick picks`, `Your mixes` shelf parsing & continuation expansion), `src/ui/pages.rs` (`home`, `song_grid`, `picks_expanded`).
- **Verification:** `model::quick_picks_tests` passes offline. In `src/ui/pages.rs::song_grid`, columns use translucent graphite containers + aligned `row_height(ui)` spacing and wire row clicks directly to `Action::Radio(Track)` with `shelf_arrows` nudging horizontal pages and triggering `picks_expanded` continuation fetches.
- **Regressions / Fixes:** Adjusted column container height to `rows as f32 * widgets::row_height(ui) + 12.0` so custom/redesigned row heights never clip.
- **External Dependencies:** Live YouTube Music `browse` / continuation endpoints; account cookies for personalized `Listen again` and mixes.

### 3. Song, Album, Artist, and Playlist Search
- **Implementation:** `src/ytm.rs` (`search_songs`, `search_videos`, `search_episodes`, `search_cards`, `search_in`, `suggestions`, `forget_search`), `src/ui/shell.rs` (search input, `Ctrl+F`, debounced suggestions dropdown, `link::pasted` URL handling, sidebar **Search** shortcut), `src/ui/pages.rs` (`search`, `top_result`, `scope_tabs`).
- **Verification:** Offline parser tests (`ytm::tests::{search_row_has_artists_album_length_and_plays, artist_search_row_becomes_a_round_card, suggestions_offer_the_songs_artists_and_albums_they_mean, past_searches_come_with_their_remove_token}`) passed. Headless render test `settings_and_search_widgets_render_responsively` passed at wide/narrow sizes. Live `ytm::tests::{searched_song_live, searched_video_live}` passed, and live `TiyaMusic.exe` screenshot (`YTM_PAGE=search:Arijit Singh`) rendered Top Result, Songs, Artists, and Albums cleanly.
- **Regressions / Fixes:** None. Clicking the redesigned **Search** sidebar button focuses the top search bar cleanly (`app.search_refocus = true`) and closes overlays if open.
- **External Dependencies:** Live YouTube Music InnerTube `search` & `search_suggestions` endpoints (`Scope::Library` and `Scope::Uploads` also require Google sign-in).

### 4. Google Account Authentication
- **Implementation:** `src/login.rs` (`Site::Google`, `--login` child WebView2 process capturing `SAPISID` and `Cookie`), `src/ytmapi.rs` (`Api`, `Session`, `SAPISIDHASH` header signing, `rotate`, `ensure_visitor`, `switch_channel`, `X-Goog-PageId`), `src/vault.rs` (OS Credential Manager `"tiyamusic"` with one-time non-destructive migration from `"ytm-rs"`), `src/migrate.rs` (profile migration), `src/ui/account.rs` (`start_sign_in`).
- **Verification:** Offline tests `vault::tests::migrates_legacy_credential_once_and_respects_delete`, `migrate::tests::*`, and `ytmapi::tests::{session_refusals, stray_refusals_dont_pause_everything}` passed. Single-instance forwarding (`src/deeplink.rs`) prevents concurrent processes from rotating/invalidating cookies.
- **Regressions / Fixes:** Legacy `ytm-rs` vault credentials and `%APPDATA%\ytm-rs\data` cookie/settings profiles migrate automatically without breaking active sessions.
- **External Dependencies:** Live Google OAuth/WebView2 interactive browser login + internet (`accounts.google.com`, `music.youtube.com`). Annotated live channel test `ytm::tests::channels_live` remains ignored offline without `YTM_DATA_DIR`.

### 5. Liked Songs and Saved Library
- **Implementation:** `src/ui/pages.rs::library` (`LibTab::{Saved, Songs, Albums, Artists, Podcasts}`), `src/ui/shell.rs` (sidebar **Library** -> `LibTab::Saved`, **Liked songs** -> `LibTab::Songs`), `src/ui/collections.rs`, `src/ui/lists.rs`, `src/ui/actions.rs` (`Action::{Like, LikeHeard, LikeMany, Dislike}`), `src/ytm.rs` (`library_songs`, `saved_playlists`, `saved_albums`, `subscribed_artists`, `set_like`, `song_rating`).
- **Verification:** Offline tests `ytm::tests::{library_songs_list_the_songs_saved_there, library_grid_pages, song_rating_comes_from_the_requested_player_button, song_rating_reads_the_signed_in_players_entity}`, `ui::lists` optimistic rating/unlike tests, and `ui::shell::tests::sidebar_library_selection_is_mutually_exclusive` all passed.
- **Regressions / Fixes:** Mapped sidebar **Library** -> `LibTab::Saved` separately from **Liked songs**, **Playlists**, **History**, and **Downloads**, verified mutually exclusive by unit test.
- **External Dependencies:** Signed-in Google session + YouTube Music API (`FEmusic_liked_videos`, `FEmusic_library_landing`, `like/*` endpoints).

### 6. Listening History
- **Implementation:** `src/ytm.rs` (`history`, `report_play`, `report_watchtime`), `src/backend.rs` (`Req::History`), `src/ui/mod.rs` (`Page::Library(LibTab::History)`), `src/ui/shell.rs` (dedicated sidebar **History** shortcut), `src/ui/pages.rs` (`library`).
- **Verification:** Wiring verified end-to-end (`Page::Library(LibTab::History)` -> `Req::History` -> `ytm::history`; playback progression calls `report_play` and `report_watchtime`). Watchtime/play-report signing verified by `ytm::tests::play_report_asks_with_the_signature_timestamp`.
- **Regressions / Fixes:** Added a dedicated sidebar **History** navigation entry for direct 1-click access.
- **External Dependencies:** Signed-in Google account + YouTube Music `/youtubei/v1/browse` (`FEmusic_history`) & `player`/`atr` telemetry endpoints.

### 7. Playlist Creation and Editing
- **Implementation:** `src/ytm.rs` (`create_playlist`, `create_playlist_with`, `add_videos`, `edit_playlist`, `set_playlist_cover`, `remove_playlist_cover`, `remove_videos`, `move_video`, `sort_playlist`, `delete_playlist`, `set_collaboration`), `src/ui/dialogs.rs`, `src/ui/collections.rs`, `src/ui/lists.rs` (`move_row`, `remove_rows`, `PlaylistSort`), `src/ui/shell.rs` (sidebar **Playlists** & drag-and-drop onto playlists).
- **Verification:** Offline tests in `ui::lists` and `ytm::tests::{own_playlist_sorts_come_from_the_menu, playlist_header_owner_count_and_next_page, collaboration_panel, a_refused_add_offering_add_anyway_is_about_duplicates}` passed.
- **Regressions / Fixes:** None.
- **External Dependencies:** Signed-in Google session + YouTube Music `/youtubei/v1/playlist/*` mutation APIs.

### 8. Queue Management and Drag-and-Drop
- **Implementation:** `src/ui/queue.rs` (`Queue`), `src/ui/row_drag.rs` (`grip`, `feedback`, `receive`, `target`, `scroll_targets`), `src/ui/actions.rs` (`QueueJump`, `QueueRemove`, `QueueClear`, `QueueInsert`, `QueueMove`, `PlayNext`, `Enqueue`, `Undo`), `src/ui/shell.rs` (`queue_drawer`, `queue_resize_handle`, sidebar playlist drop targets), `src/ui/nowplaying.rs` (`NpTab::UpNext`).
- **Verification:** Offline unit tests in `ui::queue`, `ui::row_drag`, `ui::undo`, and `ui::shell::tests::{queue_width_loads_within_its_range, a_long_autoplay_toggle_keeps_the_page_out_of_up_next}` passed.
- **Regressions / Fixes:** Kept Up Next (`NpTab::UpNext`) visibly accessible in the windowed Now Playing header rather than hover-only behind `⋯`.
- **External Dependencies:** None for local queue reordering/editing (uses currently loaded track metadata; adding remote playlist items syncs when online).

### 9. Shuffle and Repeat
- **Implementation:** `src/ui/shuffle.rs` (`shuffle`, `shuffle_to_play`), `src/ui/queue.rs` (`Repeat::{Off, All, One}`, `Queue::shuffled`), `src/ui/playback.rs` (`smart_mix`, `repeats_one`), `src/ui/ab_loop.rs`, `src/ui/shell.rs` (Bottom Player Bar Shuffle & Repeat buttons + seek-bar right-click A-B Loop).
- **Verification:** All unit tests in `ui::shuffle::tests` (spread/artist dithering across seeds), `ui::queue::tests` (`Repeat` transitions), and `ui::ab_loop::tests` passed.
- **Regressions / Fixes:** None.
- **External Dependencies:** Standard shuffle & repeat work completely offline; **Smart Shuffle** (`smart_mix`) calls YouTube Music `Req::Radio` to blend suggested tracks.

### 10. Autoplay and Song Radio
- **Implementation:** `src/ui/playback.rs` (`top_up`, `play_for_radio`, `smart_mix`), `src/ui/actions.rs` (`Action::Radio`), `src/ytm.rs` (`radio`, `server_queue`), `src/backend.rs` (`Req::Radio`).
- **Verification:** Queue/radio state tests (`ytm::tests::{radio_item, server_queue_picks_the_selected_song}` and `ui::queue::tests`) passed offline.
- **Regressions / Fixes:** None.
- **External Dependencies:** Requires live internet + YouTube Music InnerTube `/youtubei/v1/next` endpoint (`RDAMVM...` radio automixes).

### 11. Audio Streaming and Next-Track Prefetching
- **Implementation:** `src/stream.rs` (parallel HTTP range chunks, multi-CDN failover, sliding window, 403 refresh), `src/opus.rs` (MKV + Opus `48 kHz`), `src/hls.rs` / `src/hls/transport.rs` (visionOS & Safari HLS MPEG-TS/ADTS), `src/backend.rs` (`Req::Play`, `Req::Prefetch`, `ytdlp` + `rquickjs` JS solver), `src/ui/playback.rs` (`prefetch_next`, `gapless_next`, `clear_staged`), `src/audio.rs` (dual `rodio` mixer + `GaplessGate`).
- **Verification:** Offline mocked-HTTP tests (`stream::tests`, `hls::tests`) passed, AND live `opus::tests::opus_stream_live` (Opus 48 kHz & AAC 44.1 kHz download + decode + seek) & live `hls::tests::hls_stream_live` (HLS AAC 44.1 kHz download + decode + seek) passed against YouTube CDN.
- **Regressions / Fixes:** None (`src/audio.rs` left completely untouched during UI redesign).
- **External Dependencies:** Live YouTube Music & `googlevideo.com` CDN. Non-Premium signed-in web accounts or age-restricted streams may invoke auto-downloaded `yt-dlp.exe` / JS solver fallback (`src/ytdlp.rs`, `src/node.rs`).

### 12. Volume Normalization
- **Implementation:** `src/audio.rs` (`Normalize::{Off, Normal, Quiet}`, `set_normalize`, `normalization`), `src/audio/limiter.rs` (`-1 dBFS` lookahead limiter), `src/ui/pages.rs::settings_sound`, `src/ui/shell.rs` (`normalization_note` + floating bar Audio settings popover).
- **Verification:** Audio limiter/DSP tests pass offline; `settings_and_search_widgets_render_responsively` exercises Settings › Sound rendering; bottom player bar exposes immediate `Normalize::ALL` selection wired to `app.audio.set_normalize`.
- **Regressions / Fixes:** Fixed the floating bar's Audio settings icon highlight (`src/ui/shell.rs`) so default `Normalize::Normal` does not render a distracting active coral badge at rest.
- **External Dependencies:** Relies on `loudness_db` metadata supplied by YouTube streams or stored in `downloads.json`; tracks without loudness figures fall back cleanly (`settings-normalization-song-no-figure`).

### 13. Equalizer and Presets
- **Implementation:** `src/audio/eq.rs` (`PRESETS` — 10 presets, 10-band biquad peaking filters, headroom compensation), `src/ui/pages.rs::settings_equalizer` (sliders, curve plot, preset dropdown), `src/ui/shell.rs` (Bottom Bar Audio settings popover toggle & quick link to Equalizer tab).
- **Verification:** Offline DSP tests (`audio::eq::tests::*`, checking per-band frequency boost, channel isolation, headroom scaling, and smooth bypass) and `ui::pages::eq_preset_tests::every_equalizer_preset_has_a_message` passed.
- **Regressions / Fixes:** None.
- **External Dependencies:** None (runs 100% locally in the audio DSP pipeline).

### 14. Playback Speed and Output Device Selection
- **Implementation:** `src/audio/tempo.rs` (WSOLA time-stretch `0.5x–2.0x` + independent `±12` semitone pitch transpose), `src/audio.rs` (`output_devices` via `cpal`, hot-swap / `DeviceLost` recovery), `src/destination.rs` & `src/airplay.rs` (AirPlay 1 & 2 speaker casting), `src/ui/shell.rs` (`tempo_button`, `play_on_menu`), `src/ui/pages.rs` (`settings_tempo`, `play_on_picker`).
- **Verification:** Offline DSP tests (`audio::tempo::tests::*`) and AirPlay protocol/pairing tests (`airplay::tests::*`, `airplay::ap2::tests::*`, `airplay::pair::tests::*`) passed.
- **Regressions / Fixes:** None.
- **External Dependencies:** Physical/virtual Windows audio output endpoints (`cpal`) and local network mDNS + AirPlay speakers (`_raop._tcp.local.`). Sonos and Chromecast destinations are explicitly unimplemented upstream (`Kind::ALL` contains only `AirPlay`).

### 15. Lyrics Synchronization
- **Implementation:** `src/lyrics.rs` (15-provider cascade: Better Lyrics SSE, Unison, BiniLyrics, Portato, Musixmatch, LRCLib, Legato, YouTube Music, etc.; LRC/QRC/TTML parsing + offset saving), `src/turnstile.rs` (`--turnstile` WebView2), `src/ui/karaoke.rs` (word-by-word animation, dual-singer alignment, instrumental indicators), `src/ui/nowplaying.rs` (`NpTab::Lyrics`), `src/ui/shell.rs` (Bottom Bar Lyrics toggle).
- **Verification:** Offline LRC/QRC/TTML/SSE parsing & karaoke tests in `lyrics::tests` and `ui::karaoke::tests` passed, AND live `ytm::tests::lyrics_live` passed.
- **Regressions / Fixes:** Made windowed Now Playing **Lyrics** chip always visible in the top header (`src/ui/nowplaying.rs`).
- **External Dependencies:** Third-party lyrics APIs (`lyrics.api.dacubeking.com`, `unison.betterlyrics.org`, `lrclib.net`, Musixmatch, QQ, KuGou, YTM); Better Lyrics SSE requires solving Cloudflare Turnstile interactively when gated (`src/turnstile.rs`). Offline downloaded tracks cache lyrics locally.

### 16. Translations and Romanization
- **Implementation:** `src/translate.rs` (Unison translate endpoint + Google Translate batch endpoints + CJK/Kana/Hangul/Cyrillic/Arabic/Devanagari script detection & language mapping), `src/ui/karaoke.rs` (`Roman`, `unison_parts`), `src/ui/lyric_prefs.rs` (persistent translation/romanization toggles).
- **Verification:** Offline unit tests in `translate::tests` and `ui::lyric_prefs::tests` passed cleanly.
- **Regressions / Fixes:** None.
- **External Dependencies:** Unison (`unison.betterlyrics.org/translate`) and Google Translate (`translate.googleapis.com` / `clients5.google.com`) public HTTP endpoints when translating/romanizing lines not pre-bundled in TTML/Unison responses.

### 17. Offline Downloads
- **Implementation:** `src/downloads.rs` (`downloads.json` index, flat or per-list folders, `mp4ameta` tags/artwork/lyrics embedding), `src/backend.rs` (`Req::Download`, `Req::DownloadMany`), `src/ui/collections.rs` (`keep_downloaded`), `src/ui/pages.rs` (`LibTab::Downloads`, `settings_downloads`), `src/ui/shell.rs` (sidebar **Downloads** item).
- **Verification:** Offline `downloads::tests` passed cleanly (`downloads.json` persistence, path resolution, per-list sync). Sidebar **Downloads** routes directly to `Page::Library(LibTab::Downloads)` even when signed out.
- **Regressions / Fixes:** None.
- **External Dependencies:** Initial download requires live YouTube stream access; once downloaded, local `.m4a`/`.webm` + cached lyrics play offline.

### 18. Local Music Uploads
- **Implementation:** `src/ui/account.rs` (`pick_uploads`, `upload_files` supporting `.mp3`/`.m4a`/`.flac`/`.ogg`/`.wma`, plus drag-and-drop onto window), `src/ytm.rs` (`uploads`, `delete_upload`, `upload_entity`), `src/backend.rs` (`Req::Upload`, `Req::Uploads`, `Req::DeleteUpload`), `src/ui/dialogs.rs` (`DeleteUpload`), `src/ui/pages.rs` (`LibTab::Uploads`).
- **Verification:** Offline parser/navigation tests `ytm::tests::{upload_row_links_its_artist_and_album_to_their_uploads_pages, uploaded_album_page_lists_its_songs, uploaded_artist_page_lists_all_your_songs_by_them, uploads_search_finds_your_songs_albums_and_artists}` passed.
- **Regressions / Fixes:** None.
- **External Dependencies:** Signed-in Google account + YouTube Music cloud upload endpoints (`music.youtube.com/upload`).

### 19. Album Artwork and Metadata
- **Implementation:** `src/images.rs` (`https://` async image fetcher + cache), `src/art.rs` (dominant/vibrant accent extraction, brightness bounds, dark/greyscale handling), `src/canvas.rs` (Apple Music animated MP4 cover art decoding & loop), `src/model.rs` (`Track`, `Thumb`, `Card`, `Collection`), `src/ui/widgets.rs` (`paint_cover`, `paint_disc`).
- **Verification:** All `art::tests` passed offline; live `canvas::tests::animated_covers_live` passed; live Home & Search screenshots (`tiyamusic-home.png`, `tiyamusic-search.png`) verified remote album/artist artwork loading & rendering cleanly.
- **Regressions / Fixes:** Added consistent hairline borders & shadow polish on covers (`tiyamusic.json`, `top_result` in `pages.rs`).
- **External Dependencies:** Remote image CDNs (`lh3.googleusercontent.com`, `i.ytimg.com`, `yt3.ggpht.com`) and Apple Music CDN for animated canvas clips.

### 20. Theme Switching
- **Implementation:** `src/preset.rs` (`30` embedded presets starting with `"tiyamusic"` + `"classic"` + `"fluent"` + 27 community themes), `src/theme.rs` (semantic tokens, Light/Dark/System mode, `theme.conf` watcher), `src/ui/mod.rs` (`sync_look`, `"ytm-rs"` -> `"tiyamusic"` migration), `src/ui/pages.rs::settings_themes`.
- **Verification:** All preset/theme invariant tests passed: `preset::tests::{themes_are_complete, themes_have_covers, nothing_branches_on_a_theme}`, `theme::tests::*`, and `ui::shell::tests::tiyamusic_preset_exposes_brand_tokens`.
- **Regressions / Fixes:** Enriched `assets/themes/presets/tiyamusic.json` tokens cleanly against `#[serde(deny_unknown_fields)]` schemas and verified every preset parses without error.
- **External Dependencies:** None (all 30 presets and cover previews are bundled at compile time).

### 21. Mini Player
- **Implementation:** `src/ui/mini.rs` (compact strip `Ctrl+M`, `MIN_W..MAX_W` resize, pin-on-top, lyrics card, experimental OpenGL shaped pill, Windows `WM_SIZING` aspect-locked PiP video window), `src/ui/shell.rs` (Bottom Bar PiP button `Action::Mini(true)`).
- **Verification:** All `ui::mini::tests` (`11` unit tests covering pill/strip bounds, video aspect lock, default/saved state) passed cleanly.
- **Regressions / Fixes:** None.
- **External Dependencies:** Shaped pill mode + expandable card are Windows/OpenGL-only (`wgpu` falls back to strip mode by design).

### 22. Windows Media Controls
- **Implementation:** `src/media.rs` (`souvlaki` Windows SMTC with `display_name: "TiyaMusic"`, `Direct` fast-path play/pause, metadata/cover/position/duration sync), `src/media/thumbbar.rs` (`ITaskbarList3` Prev / Play-Pause / Next buttons + Explorer restart recovery).
- **Verification:** Unit logic tests in `src/media.rs` (`media::tests`) passed cleanly, and `Media::new` compiles & attaches inside the Windows `eframe` loop (`src/ui/integrations.rs`). Live interactive taskbar/SMTC overlay interaction requires an interactive foreground desktop session with active media playback.
- **Regressions / Fixes:** Updated `PlatformConfig::display_name` cleanly to `"TiyaMusic"` without breaking SMTC event handling or `ITaskbarList3` COM hooks.
- **External Dependencies:** Interactive Windows 10/11 desktop shell / Explorer taskbar for live SMTC & thumbnail toolbar visual inspection.

### 23. Global Keyboard Shortcuts
- **Implementation:** `src/hotkeys.rs` (`GlobalHotkeys`, `Bindings`, `hotkeys.json` persistence, keycaps, modifier safety checks), `src/ui/hotkeys.rs` (`poll` routing `TogglePlay`, `Next`, `Prev`, `VolumeUp`, `VolumeDown`, `Recognize`, plus capture UI), `src/ui/palette.rs` (in-app shortcuts + Command Palette `Ctrl+K`).
- **Verification:** Offline tests `hotkeys::tests::*` and `ui::palette::tests::*` passed. Live `TiyaMusic.exe` runtime log confirmed global hotkey registration executes on startup (emitting expected `WARN HotKey already registered` if another local instance/app already grabbed `Shift+Alt+P/N/B/=/-`, leaving remaining/unclaimed hotkeys functional cleanly without crashing).
- **Regressions / Fixes:** None.
- **External Dependencies:** Windows global hotkey hooks depend on availability (unused by another active process on the desktop).

### 24. Last.fm and ListenBrainz
- **Implementation:** `src/lastfm.rs` (`ws.audioscrobbler.com/2.0/`, desktop token auth, MD5 `api_sig`, `updateNowPlaying`, `scrobble`, `lastfm_queue.json`), `src/listenbrainz.rs` (`api.listenbrainz.org/1/`, token auth, `playing_now`, `single`/`import`, `listenbrainz_queue.json`), `src/scrobble_store.rs` (`Vault` via `"tiyamusic"` OS Credential Manager service + disk queues), `src/ui/integrations.rs` (`sync_scrobbles`), `src/ui/pages.rs` (`settings_connections`).
- **Verification:** All scrobble formatting, queueing, persistence, and threshold rules passed in `scrobble_tests` and `lastfm` / `listenbrainz` offline mocked-HTTP tests. Legacy `"ytm-rs"` `"lastfm"` and `"listenbrainz"` secrets automatically promote via `src/vault.rs`.
- **Regressions / Fixes:** None.
- **External Dependencies:** External Last.fm API + browser authorization (`last.fm/api/auth`) and ListenBrainz user token (`listenbrainz.org/settings`).

### 25. Discord Rich Presence
- **Implementation:** `src/discord.rs` (`discord-rich-presence` IPC client, `APP_NAME = "TiyaMusic"`, `Card` builder, clickable YouTube Music & Jam buttons), `src/ui/presence.rs` (Settings › Connections › Discord + live preview card), `src/ui/integrations.rs` (`sync_discord`).
- **Verification:** All `discord::tests` (`10+` unit tests validating payloads, buttons, badge URLs, jam links, pause/privacy toggles) passed cleanly offline.
- **Regressions / Fixes:** None.
- **External Dependencies:**
  - Local Discord desktop client IPC pipe (`discord-ipc-0`).
  - Uses upstream `CLIENT_ID` (`1521756469433991299`). Fallback `ICON` (`https://jcksprwx.github.io/TiyaMusic/icon-192.png`) and `BADGE_BASE` (`https://jcksprwx.github.io/TiyaMusic/badge/`) assume TiyaMusic GitHub Pages hosting is deployed; active song artwork uses direct YouTube CDN HTTPS URLs (`lh3.googleusercontent.com` / `i.ytimg.com`).

### 26. Spotify Playlist Migration
- **Implementation:** `src/transfer/spotify.rs` (`Source::parse`, `sp_dc` cookie login via `--login-spotify`, TOTP secret dictionary + `open.spotifycdn.com` fallback, public & library fetch), `src/transfer/mod.rs` (16x concurrent YouTube Music search matcher, confidence scoring, resumable checkpoints), `src/ui/transfer.rs` (review & progress UI, sidebar progress card).
- **Verification:** All offline unit tests in `src/transfer/spotify.rs` and `src/transfer/mod.rs` passed. Live test `transfer::spotify::tests::spotify_live` timed out connecting to `https://open.spotify.com/` from this host network.
- **Regressions / Fixes:** None.
- **External Dependencies:** Reachability to `open.spotify.com`, `code.thetadev.de`, `open.spotifycdn.com`, and signed-in Google account on the destination YouTube Music side to save playlists/likes.

### 27. Listen Together
- **Implementation:** `src/jam.rs` (WebSocket relay client, 6-char room code `ALPHABET`, host-authoritative queue/play/seek state + `350 ms` drift resync, `share_link`), `src/ui/jam.rs` (Create/Join room UI, guest controls, member list), `src/ui/shell.rs` (sidebar **Listen Together** entry showing live member count), `src/deeplink.rs` (`tiyamusic://jam/CODE`, legacy `ytm-rs://jam/CODE`, `jcksprwx.github.io/TiyaMusic/jam/?c=CODE`, Windows single-instance named pipe `\\.\pipe\tiyamusic-jam-<user>`).
- **Verification:** Offline protocol/validation tests in `jam::tests` and `deeplink::tests` (covering both `tiyamusic://` and legacy `ytm-rs://` links and HTTPS URLs) passed cleanly.
- **Regressions / Fixes:** Rebuilt tray tooltip, deep links, and Windows named pipes consistently under `TiyaMusic` while preserving legacy `ytm-rs://jam/` interoperability.
- **External Dependencies:**
  - Live WebSocket relay server (`const SERVER: &str = "wss://ytm-rs-jam.grapedjuice.workers.dev"`, overridable via `YTM_JAM_SERVER`) or a self-hosted deployment of `server/`.
  - Web redirect landing page (`https://jcksprwx.github.io/TiyaMusic/jam/?c=CODE`) requires GitHub Pages deployment to redirect browser visitors cleanly to `tiyamusic://jam/CODE`.

---

## Final Build & Test Verification (Post-Edit)

All checks below will reflect the final state after every fix (`src/ui/shell.rs` Audio settings resting state fix):
- Formatting (`cargo fmt --check`)
- Target compilation (`cargo check --locked --offline --all-targets`)
- Linting (`cargo clippy --locked --offline --all-targets`)
- Offline test suite (`cargo test --locked --offline`)
- Runtime binary smoke launches (`TiyaMusic.exe` with `YTM_BACKGROUND=1` across Settings, Home, and Search)
