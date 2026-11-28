# TiyaMusic License & Third-Party Notices

---

## 1. Application License (GNU GPL v3.0)

**TiyaMusic** is free software: you can redistribute it and/or modify it under the terms of the **GNU General Public License as published by the Free Software Foundation, version 3** (`GPL-3.0-only`).

- Full license text: [LICENSE](LICENSE)
- Author: **Rituraj**
- Source repository: `https://github.com/jcksprwx/TiyaMusic`

TiyaMusic is a rebranding, Windows desktop UI redesign, and continuation derived from:
- **`ytm-rs`** by **grapedjuice** (`https://github.com/grapedjuice/ytm-rs`), licensed under **GNU GPL-3.0**.  
In accordance with GPL-3.0 Section 5(a), modified files carry updated attribution, brand notices, and documentation distinguishing TiyaMusic releases from upstream `ytm-rs`.

---

## 2. Incorporated & Adapted Components

- **Audio Fingerprinting (`src/recognize/*`):**  
  Adapted from **SongRec** by marin-m and contributors (`https://github.com/marin-m/SongRec`), **GNU GPL-3.0**.
- **Kawarp Animated Background Shader (`src/shader.rs`, `src/art.rs`):**  
  Ported from **Better Lyrics** Kawarp shader (`https://github.com/better-lyrics`), **MIT License**.
- **Community Theme Presets (`assets/themes/presets/`):**  
  Adapted from the Better Lyrics theme store; each preset JSON (`"creators"` field) and the in-app **Settings › Themes** & **Settings › About** screens credit the individual theme creators.
- **YouTube Cipher Challenge Solver (`assets/ejs/yt.solver.*.min.js`):**  
  From **`yt-dlp/ejs`** (`https://github.com/yt-dlp/ejs`), **Unlicense / MIT** compatible distribution alongside **`yt-dlp`** runtime download helper (`Unlicense`).
- **Patched Rust Dependencies (`vendor/`):**
  - `vendor/epaint` (MIT / Apache-2.0 — RTL shaping patch documented in source)
  - `vendor/souvlaki` (MIT — immediate MPRIS state sync & shuffle/repeat additions documented in source)
  - `vendor/winit` (Apache-2.0 — Win32 resize/move loop & X11 scaling fixes documented in source)

---

## 3. Fonts, Icons & Media Assets

| Asset | License | Notes |
| :--- | :--- | :--- |
| **Inter** (`assets/fonts/Inter-*.ttf`) | **SIL OFL 1.1** | Primary interface typeface (subset to Latin, Vietnamese, Greek, Cyrillic) |
| **DM Sans** | **SIL OFL 1.1** | Bundled lyrics/preset typeface |
| **Google Sans Flex** | **SIL OFL 1.1** | Bundled lyrics/preset typeface |
| **Figtree** | **SIL OFL 1.1** | Bundled lyrics/preset typeface |
| **Instrument Sans** | **SIL OFL 1.1** | Bundled lyrics/preset typeface |
| **Lucide Icons** (`assets/fonts/lucide.ttf`) | **ISC License** | UI icon glyphs |
| **TiyaMusic Logo, App Icon & Cover (`assets/icon/`, `assets/themes/covers/tiyamusic.jpg`)** | **GPL-3.0** | Original vector emblem & artwork created for TiyaMusic |

---

## 4. Windows Binary & Crate Ecosystem Notices

TiyaMusic statically compiles Rust crates declared in `Cargo.toml` and `Cargo.lock` (including `egui`/`eframe`, `rodio`, `symphonia`, `rusty-opus`, `flacenc`, `lofty`, `mp3lame-encoder`, `mp3lame-sys`, `openh264`, `rquickjs`, `wgpu`, `tokio`, `reqwest`, `wry`/`tao`, `windows`, `keyring`, `global-hotkey`, `tray-icon`, `mdns-sd`, `mp4ameta`, `fluent-templates`). Permissive crates (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `MPL-2.0`, `Zlib`, `Unicode-3.0`) and `mp3lame-encoder` / `mp3lame-sys` (**LGPL-3.0**) are compatible with TiyaMusic's **GNU GPL-3.0-only** distribution.

- **Optional External FFmpeg:** TiyaMusic does **not** bundle FFmpeg binaries; built-in encoders handle M4A, MP3, OPUS, FLAC, and WAV offline, while optional user-installed `ffmpeg.exe` (`>= 4.4`) on `PATH`, `<data_dir>\bin\ffmpeg.exe`, or `YTM_FFMPEG_PATH`/`TIYAMUSIC_FFMPEG_PATH` is automatically probed without extra runtime dependencies.
- **Microsoft Edge WebView2 SDK Loader (`WebView2Loader.dll`):** When distributed with `x86_64-pc-windows-gnu` builds, `WebView2Loader.dll` is the Microsoft WebView2 SDK redistributable loader binary bundled via `webview2-com-sys` (**MIT License**).
- **MinGW / WinLibs Static C++ Runtime (`windows-gnu` builds):** Statically linked `libstdc++` and `libgcc` runtime libraries carry the **GCC Runtime Library Exception v3.1**, and `winpthreads` carries **MIT / BSD-style** licensing compatible with GPL-3.0 distribution.
