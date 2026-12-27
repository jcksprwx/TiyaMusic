// Embed the app icon into the Windows executable (Explorer, taskbar, shortcuts).
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/icon.ico");
    theme_presets();
    locales();
    // Recognize song's Core Audio tap is macOS 14.2 on: weakly, so the app still starts on
    // older macOS, which it checks before tapping.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,CoreAudio");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
            let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
            let mut shadowed = false;
            for (src_name, dst_name) in [
                ("libstdc++.a", "libstdc++.dll.a"),
                ("libwinpthread.a", "libwinpthread.dll.a"),
            ] {
                if let Ok(out) = std::process::Command::new("x86_64-w64-mingw32-gcc")
                    .arg(format!("-print-file-name={src_name}"))
                    .output()
                {
                    let p = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                    let src = std::path::PathBuf::from(&p);
                    if src.is_file() && std::fs::copy(&src, out_dir.join(dst_name)).is_ok() {
                        shadowed = true;
                    }
                }
            }
            if shadowed {
                println!("cargo:rustc-link-search=native={}", out_dir.display());
            }
            println!("cargo:rustc-link-arg=-static-libstdc++");
            println!("cargo:rustc-link-arg=-static-libgcc");
        }
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon/icon.ico")
            .set_manifest(MANIFEST)
            .set("ProductName", "TiyaMusic")
            .set("FileDescription", "TiyaMusic — Your Music. Your World.")
            .set("CompanyName", "Rituraj")
            .set(
                "LegalCopyright",
                "Copyright © Rituraj — GNU General Public License v3.0 (based on ytm-rs by grapedjuice)",
            )
            .set("OriginalFilename", "TiyaMusic.exe")
            .set("InternalName", "TiyaMusic");
        res.compile()
            .expect("failed to embed Windows icon and version metadata");
    }
}

// The segment heap returns freed memory to the OS far more readily than the default
// NT heap, which keeps the resident footprint down after bursts (images, JSON).
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <heapType xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings">SegmentHeap</heapType>
    </windowsSettings>
  </application>
</assembly>
"#;

// Embed every built-in theme (assets/themes/presets/<id>.json) as a table of id and text.
fn theme_presets() {
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("assets/themes/presets");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect()
        })
        .unwrap_or_default();
    entries.sort();
    let mut out = String::from("&[\n");
    for p in entries {
        println!("cargo:rerun-if-changed={}", p.display());
        let id = p.file_stem().unwrap().to_string_lossy();
        out += &format!(
            "    ({id:?}, include_str!({:?})),\n",
            p.display().to_string()
        );
    }
    out += "]\n";
    std::fs::write(
        std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("theme_presets.rs"),
        out,
    )
    .unwrap();
}

// Embed every language's files (locales/<lang>/*.ftl) as a table of language, percent
// translated and texts. src/i18n.rs reads only the ones a run shows, so the percent, which
// takes them all, is worked out here. .github/scripts/translations.cjs counts the same way.
fn locales() {
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("locales");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut langs: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    langs.sort();
    let english = message_ids(&dir.join("en-US"));
    let mut out = String::from("&[\n");
    for lang in langs {
        println!("cargo:rerun-if-changed={}", lang.display());
        let mut files: Vec<_> = std::fs::read_dir(&lang).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ftl")).collect();
        files.sort();
        // Rounded down, so 100 is only ever a complete language.
        let percent = message_ids(&lang).intersection(&english).count() * 100 / english.len();
        out += &format!("    ({:?}, {percent}, &[\n", lang.file_name().unwrap().to_string_lossy());
        for p in files {
            println!("cargo:rerun-if-changed={}", p.display());
            out += &format!("        include_str!({:?}),\n", p.display().to_string());
        }
        out += "    ]),\n";
    }
    out += "]\n";
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("locales.rs"), out).unwrap();
}

// The ids a language's files define: a message starts a line with its id, and its other
// lines are indented.
fn message_ids(lang: &std::path::Path) -> std::collections::HashSet<String> {
    let mut ids = std::collections::HashSet::new();
    for p in std::fs::read_dir(lang).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ftl")) {
        for line in std::fs::read_to_string(&p).unwrap().lines() {
            if let Some((id, _)) = line.split_once('=') {
                let id = id.trim_end_matches(' ');
                if id.starts_with(|c: char| c.is_ascii_alphabetic()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                    ids.insert(id.to_owned());
                }
            }
        }
    }
    ids
}
