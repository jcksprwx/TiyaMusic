# TiyaMusic Windows Build Plan (Windows 10 & Windows 11 x64)

> **Target Architecture:** Windows 10 & Windows 11 x64 (`x86_64`)  
> **Upstream Baseline:** `ytm-rs` v0.4.0 (`Cargo.toml`, `build.rs`, `installer/ytm-rs.iss`, `.github/workflows/{tests,release}.yml`)

---

## 1. Local Toolchain & Host Audit Findings

| Tool / Component | Observed Host State | Impact & Notes |
| :--- | :--- | :--- |
| **Rust Compiler & Cargo** | `rustc 1.99.1`, `cargo 1.99.1` | Supports `edition = "2024"` cleanly |
| **Active Rust Target** | `stable-x86_64-pc-windows-gnu` *(default)* | Installed alongside `stable-x86_64-pc-windows-msvc` |
| **MSVC C++ Build Tools** | **Not installed** (`cl.exe`, `link.exe`, `vswhere.exe` absent) | Prevents compiling/linking `x86_64-pc-windows-msvc` until Visual Studio Build Tools + Windows 10/11 SDK are installed |
| **GNU Toolchain (`PATH` Conflict)** | `llvm-mingw-20261020-ucrt-x86_64\bin` precedes WinLibs `mingw64\bin` on default `PATH` | Default `cargo check` failed linking build scripts (`lld: error: unable to find library -lgcc_eh`/`-lgcc`). **Workaround:** prepend WinLibs `mingw64\bin` to `$env:PATH` |
| **WinLibs GCC + NASM** | Present (`mingw64\bin` includes GCC + `nasm.exe`) | Verified working for `cargo check` and `cargo test` under GNU target |
| **Inno Setup 6 (`ISCC.exe`)** | **Not installed** at `C:\Program Files (x86)\Inno Setup 6\ISCC.exe` | Required before building Windows `.exe` setup installers locally |

---

## 2. Build Environments & Commands

### 2.1 Local Development (Current Host — WinLibs GNU Workaround)
Until Visual Studio C++ Build Tools are installed, prepend the WinLibs `mingw64\bin` folder to `PATH` in PowerShell sessions before running Cargo commands:

```powershell
$env:PATH = "C:\Users\geeta\AppData\Local\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin;" + $env:PATH

cargo check --locked --all-targets
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

- **Baseline verification observed with this configuration:**
  - `cargo check --locked --all-targets`: passed (`0` errors, `0` warnings)
  - `cargo test --locked`: passed (`761 passed; 0 failed; 43 ignored`)

### 2.2 Production & CI Standard (`x86_64-pc-windows-msvc`)
Upstream CI (`.github/workflows/tests.yml` and `.github/workflows/release.yml`) builds native Windows releases with the **MSVC toolchain** (`x86_64-pc-windows-msvc`). Recommended host setup for TiyaMusic release engineering:

1. Install **Visual Studio 2022 Build Tools** (workload: *Desktop development with C++*, including MSVC v143 toolset and Windows 10/11 SDK).
2. Switch default toolchain:
   ```powershell
   rustup default stable-x86_64-pc-windows-msvc
   ```
3. Install **Inno Setup 6** (used by `installer\tiyamusic.iss`):
   ```powershell
   winget install JRSoftware.InnoSetup
   ```
4. *(Optional permanently)* Ensure `llvm-mingw` does not shadow other compilers if keeping `gnu` installed.

### 2.3 Release Optimization Profile (`Cargo.toml`)
Preserve the upstream release tuning (and ensure all binaries keep `edition = "2024"` and `Cargo.lock` determinism):
- `[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "unwind"`
- `[profile.dev.package."*"]`: `opt-level = 2` (keeps audio/video DSP, `rquickjs`, and `egui` usable in debug builds)

---

## 3. Build Pipeline (`build.rs`)

`build.rs` executes two build-time responsibilities that directly feed TiyaMusic branding and Windows binaries:

1. **Windows Resources (`winresource` under `cfg(windows)`):**
   - Embeds `assets/icon/icon.ico` as the executable icon (`set_icon("assets/icon/icon.ico")`).
   - Embeds the Windows application manifest enabling `SegmentHeap` (`<heapType xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings">SegmentHeap</heapType>`) to curb heap fragmentation during image/JSON bursts.
   - Rebuilds when `build.rs` or `assets/icon/icon.ico` changes.
2. **Embedded Theme Generation:**
   - Scans `assets/themes/presets/*.json` and `assets/themes/covers/*.jpg` to generate `$OUT_DIR/theme_presets.rs` (`EMBEDDED_PRESETS`) and `$OUT_DIR/theme_covers.rs` (`EMBEDDED_COVERS`).
   - Adding or modifying `assets/themes/presets/tiyamusic.json` and `assets/themes/covers/tiyamusic.jpg` automatically compiles them into the binary via `build.rs`.

---

## 4. Packaging & Distribution Targets (Windows 10 & Windows 11 x64)

Target only **Windows x64** (`x86_64-pc-windows-msvc`) for TiyaMusic unless ARM64 Windows hardware is explicitly added later.

### 4.1 Windows Installer (`installer/tiyamusic.iss`)
Fork `installer/ytm-rs.iss` -> `installer/tiyamusic.iss` with:
- `#define AppName "TiyaMusic"`
- `#define AppExe "TiyaMusic.exe"` *(matching `[package].name` or `[[bin]]` output in `Cargo.toml`)*
- Fresh unique `AppId` GUID *(distinct from upstream `{6E0B7C4A-2D1F-4C8E-9B3A-7F5D1E2A9C40}` so side-by-side installs never overwrite `ytm-rs`)*
- `MinVersion=10.0`, `ArchitecturesAllowed=x64compatible`, `ArchitecturesInstallIn64BitMode=x64compatible`
- `PrivilegesRequired=lowest` with `PrivilegesRequiredOverridesAllowed=dialog` (UAC-free per-user default, optional all-users)
- `Compression=lzma2/ultra`, `SolidCompression=yes`
- `OutputBaseFilename=TiyaMusic-setup-{#AppVersion}`
- Registry protocol keys under `Software\Classes\tiyamusic` (`tiyamusic://` Listen Together invites & notification activation)
- `[UninstallDelete]` cleanup for `{userappdata}\TiyaMusic\data\updates` and `{userprograms}\{#AppName}\{#AppName}.lnk`

**Build command:**
```powershell
cargo build --release --locked
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" /Q "/DAppVersion=<version>" installer\tiyamusic.iss
```
Output: `installer\Output\TiyaMusic-setup-<version>.exe`

### 4.2 Portable ZIP Distribution
Bundle the standalone x64 executable with the portable marker:
- `TiyaMusic.exe` (from `target\release\`)
- `installer\portable.txt` (updated for `TiyaMusic` / `%APPDATA%\TiyaMusic`; presence beside `.exe` forces `data_dir()` to `<exe_dir>\data`)
- `README.md`
- `LICENSE` (unmodified GNU GPL v3.0)

**Build command:**
```powershell
$out = "installer\Output\portable"
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "target\release\TiyaMusic.exe", "installer\portable.txt", "README.md", "LICENSE" $out
& "$env:SystemRoot\System32\tar.exe" -a -c -f "installer\Output\TiyaMusic-portable-<version>.zip" -C $out TiyaMusic.exe portable.txt README.md LICENSE
```

### 4.3 CI Workflows (`.github/workflows/`)
- **`tests.yml`:** Restrict or keep `windows-latest` runner executing:
  - `cargo test --locked`
  - `cargo clippy --locked --all-targets -- -D warnings`
- **`release.yml`:**
  - Verify `Cargo.toml` `version` matches `#define AppVersion` in `installer/tiyamusic.iss` and tag `v<version>`.
  - Build x64 release binary, Inno Setup `.exe`, portable `.zip`, and generate `.sha256` digests consumed by `src/update.rs`.

---

## 5. Phased Execution & Verification Gate (Post-Approval)

1. **Phase 1 — Branding & Identity:** Update `Cargo.toml`, icons (`assets/icon/`), Windows constants (`vault.rs`, `deeplink.rs`, `notify.rs`, `downloads.rs`, `tray.rs`, `media.rs`, `main.rs`), UI labels/locales, `installer/tiyamusic.iss`, and external service identifiers (`update.rs`, `discord.rs`, `jam.rs`).
2. **Phase 2 — Premium Redesign:** Author `assets/themes/presets/tiyamusic.json` + custom vector logo mark + Windows 11 backdrop/chrome/Now Playing polish in `src/ui/` and `src/backdrop.rs`.
3. **Phase 3 — Validation Checklist (Before Release):**
   - `cargo check --locked --all-targets` (0 warnings)
   - `cargo test --locked` (0 failures across all non-ignored tests)
   - `cargo clippy --locked --all-targets -- -D warnings` (0 warnings)
   - `cargo build --release --locked`
   - Smoke test on Windows 10 & Windows 11 x64: installer vs portable mode, SMTC & Taskbar ThumbBar, Win11 Mica/Acrylic & Snap Layouts, OpenGL vs `wgpu` fallback, WebView2 login, Opus/AAC/HLS playback, Karaoke lyrics & audio DSP.
