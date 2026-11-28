# TiyaMusic Data & Credential Migration Strategy

> **Scope:** Upgrading existing `ytm-rs` users on Windows 10 and Windows 11 x64 to **TiyaMusic** without losing settings, offline download records, cached lyrics, or signed-in credentials.

---

## 1. Design Principles

1. **Non-Destructive:** Existing `%APPDATA%\ytm-rs\data` files and legacy Windows Credential Manager entries (`SERVICE = "ytm-rs"`) are **never deleted or modified** during migration, ensuring safe rollback at any time.
2. **One-Time & Idempotent:** Migration runs once on first launch of an uninitialized `TiyaMusic` profile and writes a `.migrated-from-ytm-rs` marker file in `%APPDATA%\TiyaMusic\data`.
3. **Zero Zombie Logins:** Migrated secrets are promoted forward into Windows Credential Manager under `SERVICE = "tiyamusic"`. Calling **Sign out** (`vault::delete`) records the key as resolved in `.vault-migrated` so legacy `ytm-rs` credentials never automatically log the user back in on subsequent launches.
4. **Atomic Writes:** Individual file copies write to `<file>.migrate.tmp` and atomically rename into place, preventing half-written `app.ron` or `downloads.json` files if interrupted.

---

## 2. Profile Directory Migration (`src/migrate.rs`)

### Paths Affected
- **Legacy Standard Data Directory:** `%APPDATA%\ytm-rs\data` (`directories::ProjectDirs::from("", "", "ytm-rs")`)
- **New Standard Data Directory:** `%APPDATA%\TiyaMusic\data` (`directories::ProjectDirs::from("", "", "TiyaMusic")`)
- **Portable Mode (`portable.txt` next to `TiyaMusic.exe`):** Continues using `<exe_dir>\data` directly (no AppData migration triggered).
- **Custom Profile Overrides (`TIYAMUSIC_DATA_DIR` / `YTM_DATA_DIR`):** Bypasses AppData migration to keep test/dev profiles isolated.

### Execution Order at Startup (`src/main.rs`)
1. `migrate::migrate_default_profile_if_needed()` runs **immediately before `init_logging()`** and `eframe::run_native` so `tiyamusic.log` and `app.ron` are only opened *after* legacy state has been copied into `%APPDATA%\TiyaMusic\data`.
2. Guards checked before copying:
   - Legacy source `%APPDATA%\ytm-rs\data` exists.
   - Destination `%APPDATA%\TiyaMusic\data\.migrated-from-ytm-rs` does **not** exist.
   - None of `app.ron`, `downloads.json`, `ytmapi.json`, or `playlists` exist in `%APPDATA%\TiyaMusic\data` (protects existing TiyaMusic profiles from being overwritten).
3. Recursively copies all user files (`app.ron`, `downloads.json`, `lyrics/`, `translations/`, `playlists`, `ytmapi.json`, `app_icon`, `renderer`, `lastfm_queue.json`, `listenbrainz_queue.json`, `theme.conf`, `cache/`, etc.) while skipping legacy runtime/updater artifacts (`updates/`, `ytm-rs.log`, `ytm-rs.prev.log`).
4. Writes `.migrated-from-ytm-rs` summarizing the operation, and logs the summary once `init_logging()` is initialized.

---

## 3. Settings & Theme Compatibility (`src/ui/mod.rs`, `src/preset.rs`, `src/downloads.rs`)

- **Saved `app.ron` Preferences:** All window geometry, EQ gains, crossfade/gapless toggles, Spotify/Last.fm/Discord settings, proxy choice, language, and volume settings load unchanged from the migrated `app.ron`.
- **Default Theme Upgrade:** If migrated `app.ron` stored `"theme": "ytm-rs"`, `src/ui/mod.rs` maps `"ytm-rs"` -> `preset::DEFAULT_ID` (`"tiyamusic"`) so Settings › Themes highlights **TiyaMusic** cleanly while applying the new coral-pink/charcoal look. Any other chosen preset (e.g. `classic`, `fluent`, `apple-music`) is preserved verbatim.
- **Offline Downloads (`Music\ytm-rs` vs `Music\TiyaMusic`):** `downloads.json` indexes each downloaded track by full absolute path (`Entry.path`). Migrated `.m4a` tracks stored in `%USERPROFILE%\Music\ytm-rs` continue playing offline immediately with zero file moves, while future default downloads save to `%USERPROFILE%\Music\TiyaMusic`.
- **Deep Links (`src/deeplink.rs`):** Installed TiyaMusic registers `tiyamusic://`, while `deeplink::parse` continues accepting legacy `ytm-rs://jam/<CODE>` links seamlessly.

---

## 4. Credential Vault Migration (`src/vault.rs`)

All secrets (Google YouTube Music cookies, Spotify `sp_dc`, Last.fm session, ListenBrainz token, HTTP/SOCKS proxy credentials) live in Windows Credential Manager (split automatically at 2,560-byte chunks).

1. **Primary Namespace:** `SERVICE = "tiyamusic"`
2. **Legacy Namespace:** `LEGACY_SERVICE = "ytm-rs"`
3. **Read & Promote Flow (`vault::get(name, data_dir)`):**
   - Queries `SERVICE = "tiyamusic"` first.
   - On cache miss (`NoEntry`), if `name` is not yet marked in `<data_dir>\.vault-migrated`:
     - Resolves the legacy Credential Manager key (bare `name` for default AppData profile, or `name (<data_dir>)` for portable/custom paths).
     - Reads the secret (including multi-chunk `#2`, `#3` parts) from `LEGACY_SERVICE = "ytm-rs"`.
     - If found, writes all chunks into `SERVICE = "tiyamusic"` cleanly, marks `name` in `.vault-migrated`, leaves `LEGACY_SERVICE = "ytm-rs"` untouched, and returns the secret transparently.
4. **Sign-Out Integrity (`vault::delete`):**
   - Marks `name` in `.vault-migrated` and deletes only the `SERVICE = "tiyamusic"` entry, preventing re-import on restart while keeping legacy `ytm-rs` independent.
