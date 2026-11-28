# Installing TiyaMusic on Windows 10 & Windows 11 (x64)

TiyaMusic is distributed for Windows 10 and Windows 11 x64 in two main formats inside `dist\`: an **Installer** (`TiyaMusic-Setup.exe`) and a **Portable ZIP** (`TiyaMusic-Portable.zip`), alongside the standalone binary (`TiyaMusic.exe`).

---

## System Requirements

- **Operating System:** Windows 10 (version 1903+) or Windows 11, **64-bit (x64)**
- **Graphics:** OpenGL 3.3+ compatible GPU driver (default `glow` renderer) or Vulkan-capable GPU (optional `wgpu` renderer in Settings)
- **WebView2 Runtime:** Required only for the interactive Google sign-in, Spotify sign-in, and Better Lyrics Turnstile windows. Pre-installed on Windows 11 and updated Windows 10 PCs; if absent, offline downloads, anonymous browsing, and playback still operate without crashing.

---

## Option 1: Windows Installer (`TiyaMusic-Setup.exe`) — Recommended

1. Run **`TiyaMusic-Setup.exe`**.
2. Choose **Install for me only** *(default, installs to `%LOCALAPPDATA%\Programs\TiyaMusic` with no Administrator/UAC prompt)* or **Install for all users** *(installs to `C:\Program Files\TiyaMusic`)*.
3. Optionally check **Create a desktop shortcut**.
4. Click **Install**. Setup automatically:
   - Installs `TiyaMusic.exe` (and `WebView2Loader.dll` if built with the GNU toolchain).
   - Creates Start Menu shortcuts (`TiyaMusic` and `Uninstall TiyaMusic`).
   - Registers the `tiyamusic://` protocol handler for **Listen Together** jam links and Windows Toast notifications.
   - Enables Windows System Media Transport Controls (SMTC), Taskbar Thumbnail Toolbar buttons, and silent in-app background updates.

### Upgrading an Existing TiyaMusic Installation
- Run the newer **`TiyaMusic-Setup.exe`** (or allow the built-in updater in **Settings › About › Updates** to apply it automatically).
- All user settings (`app.ron`), downloaded tracks (`Music\TiyaMusic`), cached lyrics, playlists, and Windows Credential Manager tokens are stored outside the program folder in `%APPDATA%\TiyaMusic\data\` and **preserved across upgrades**.

### Upgrading / Migrating from `ytm-rs`
On first launch in standard (non-portable) mode:
- TiyaMusic detects legacy `%APPDATA%\ytm-rs\data` and performs a one-time, non-destructive atomic copy into `%APPDATA%\TiyaMusic\data` (marked with `.migrated-from-ytm-rs`).
- Stored Google, Spotify, Last.fm, ListenBrainz, and proxy credentials in Windows Credential Manager (`ytm-rs` service) are automatically promoted into `tiyamusic` on first read without deleting the legacy credentials.

---

## Option 2: Portable ZIP (`TiyaMusic-Portable.zip`)

1. Extract all files from **`TiyaMusic-Portable.zip`** into any writable folder (e.g., `D:\Apps\TiyaMusic` or a USB drive).
   - Keep **`portable.txt`** and (if present) **`WebView2Loader.dll`** in the same directory as **`TiyaMusic.exe`**.
2. Double-click **`TiyaMusic.exe`**.
3. Because `portable.txt` sits next to the executable:
   - All configuration, caches, and logs are saved inside `.\data\` in the extracted folder rather than `%APPDATA%\TiyaMusic\data`.
   - Automatic updates swap `TiyaMusic.exe` cleanly in place using `TiyaMusic.exe.old` / `TiyaMusic.exe.new`.
4. To switch a portable copy to standard `%APPDATA%\TiyaMusic` storage, delete `portable.txt`. To upgrade a portable copy manually, replace `TiyaMusic.exe` (and `WebView2Loader.dll` if present) while keeping `portable.txt` and `.\data\`.

---

## Option 3: Standalone Binary (`dist\TiyaMusic.exe`)

- Run `TiyaMusic.exe` directly from a folder containing `WebView2Loader.dll` (if built with `x86_64-pc-windows-gnu`).
- Settings and caches are stored in `%APPDATA%\TiyaMusic\data` unless a `portable.txt` file exists in the same folder or `YTM_DATA_DIR` is set.

---

## Uninstalling TiyaMusic

1. Open **Windows Settings › Apps › Installed apps › TiyaMusic › Uninstall** *(or Start Menu › Uninstall TiyaMusic)*.
2. Setup cleanly removes:
   - `TiyaMusic.exe`, `WebView2Loader.dll`, `README.md`, and `LICENSE` from the install directory.
   - Start Menu shortcuts and optional Desktop shortcut (plus per-user custom app icon shortcut copies under `%APPDATA%\Microsoft\Windows\Start Menu\Programs\TiyaMusic`).
   - `Software\Classes\tiyamusic` URL protocol keys and `%APPDATA%\TiyaMusic\data\updates`.
3. User profile data (`%APPDATA%\TiyaMusic\data`) and downloaded music (`Music\TiyaMusic`) are preserved unless you manually delete them; Windows Credential Manager entries can be cleared by signing out in **Settings › Account** before uninstalling.
