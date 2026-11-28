# Building TiyaMusic for Windows 10 & Windows 11 (x64)

This document describes how to compile optimized release binaries and package Windows x64 distribution artifacts into `dist\`.

---

## Prerequisites

1. **Rust Toolchain (`1.85+` / Edition `2024`):**
   - Verified with `rustc 1.99.1` and `cargo 1.99.1`.
   - **Recommended Production Target (MSVC CI Standard):**
     - Install Visual Studio 2022 Build Tools (*Desktop development with C++* + Windows 10/11 SDK) and select `stable-x86_64-pc-windows-msvc`.
     - Links `WebView2LoaderStatic.lib` statically into `TiyaMusic.exe`.
   - **Alternative Local Target (`x86_64-pc-windows-gnu`):**
     - Install **WinLibs GCC (POSIX + UCRT)** (e.g., via `winget install BrechtSanders.WinLibs.POSIX.UCRT`) and ensure its `mingw64\bin` directory precedes any `llvm-mingw` toolchain on `PATH`.
     - `build.rs` automatically shadows `libstdc++.a` and `libwinpthread.a` statically so zero MinGW runtime DLLs (`libstdc++-6.dll`, `libgcc_s_seh-1.dll`, `libwinpthread-1.dll`) are imported.
     - Under `windows-gnu`, `webview2-com-sys` imports `WebView2Loader.dll` (`target\release\build\webview2-com-sys-*\out\x64\WebView2Loader.dll`), which must be placed alongside `TiyaMusic.exe`.
2. **Inno Setup 6 (`ISCC.exe`):**
   ```powershell
   winget install --exact --id JRSoftware.InnoSetup
   ```

---

## 1. Verify Code & Run Tests

If using the WinLibs GNU toolchain, prepend `mingw64\bin` to `PATH`:

```powershell
$env:PATH = "C:\Users\geeta\AppData\Local\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin;" + $env:PATH

cargo fmt -- --check
cargo check --locked --all-targets
cargo test --locked --all-targets
```

---

## 2. Build Optimized Release Executable

```powershell
cargo build --release --locked
```

This applies `[profile.release]` (`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "unwind"`) and runs `build.rs` to embed:
- Application icon (`assets/icon/icon.ico`)
- Win32 VersionInfo (`ProductName = "TiyaMusic"`, `OriginalFilename = "TiyaMusic.exe"`, GPL-3.0 notice)
- `SegmentHeap` Windows manifest
- All 30 theme presets and cover thumbnails (`assets/themes/`)

Output binary: `target\release\TiyaMusic.exe`

---

## 3. Package Windows Distribution (`dist\`)

### A. Standalone Executable & GNU Loader (if present)
Copy `target\release\TiyaMusic.exe` (and `WebView2Loader.dll` from `target\release\build\webview2-com-sys-*\out\x64\` when building under `windows-gnu`) into `target\release\` and `dist\`.

### B. Windows Installer (`dist\TiyaMusic-Setup.exe`)
Compile the existing Inno Setup script (`installer\tiyamusic.iss`):

```powershell
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" /Q "/DAppVersion=1.2.1" installer\tiyamusic.iss
Copy-Item "installer\Output\TiyaMusic-setup-1.2.1.exe" "dist\TiyaMusic-Setup.exe" -Force
```

*(CI uses `"${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"` for system-wide Inno Setup installs; `installer\tiyamusic.iss` reads `target\release\TiyaMusic.exe` and optional `target\release\WebView2Loader.dll` via `skipifsourcedoesntexist`.)*

### C. Portable ZIP (`dist\TiyaMusic-Portable.zip`)
Stage `TiyaMusic.exe`, `installer\portable.txt`, `README.md`, `LICENSE` (and `WebView2Loader.dll` for `windows-gnu` builds) and archive with Windows built-in `tar.exe`:

```powershell
$stage = "installer\Output\portable"
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item "target\release\TiyaMusic.exe", "installer\portable.txt", "README.md", "LICENSE" $stage -Force
if (Test-Path "target\release\WebView2Loader.dll") {
    Copy-Item "target\release\WebView2Loader.dll" $stage -Force
}
& "$env:SystemRoot\System32\tar.exe" -a -c -f "dist\TiyaMusic-Portable.zip" -C $stage *
```

*(Note: `.github\workflows\release.yml` also uploads versioned filenames `TiyaMusic-setup-<version>.exe` and `TiyaMusic-portable-<version>.zip`, matching `src/update.rs::asset_name`.)*
