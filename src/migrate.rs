//! Safe, non-destructive one-time data directory migration from `ytm-rs` to `TiyaMusic`.
//!
//! When launching with the default user data directory (`%APPDATA%\TiyaMusic\data` on
//! Windows), if that directory does not yet contain user state and the legacy `ytm-rs`
//! data directory exists, files are copied forward atomically while leaving the original
//! `ytm-rs` folder completely intact.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const MARKER: &str = ".migrated-from-ytm-rs";

/// Files and directories in the legacy folder that should not be copied into TiyaMusic.
const SKIP_NAMES: &[&str] = &["updates", "ytm-rs.log", "ytm-rs.prev.log", MARKER];

/// Filenames whose presence indicates the destination profile is already initialized.
const PROFILE_FILES: &[&str] = &["app.ron", "downloads.json", "ytmapi.json", "playlists"];

pub fn default_data_dir_for(app_name: &str) -> Option<PathBuf> {
    directories::ProjectDirs::from("", "", app_name).map(|d| d.data_dir().to_path_buf())
}

/// Migrate `%APPDATA%\ytm-rs\data` -> `%APPDATA%\TiyaMusic\data` once if needed.
/// Returns a status message suitable for logging once `init_logging()` is initialized.
pub fn migrate_default_profile_if_needed() -> Option<String> {
    // Custom profile overrides and portable builds manage their own data directory directly.
    if std::env::var_os("TIYAMUSIC_DATA_DIR").is_some()
        || std::env::var_os("YTM_DATA_DIR").is_some()
        || crate::update::portable_dir().is_some()
    {
        return None;
    }
    let src = default_data_dir_for("ytm-rs")?;
    let dst = default_data_dir_for("TiyaMusic")?;
    migrate_dir_if_needed(&src, &dst)
}

pub fn migrate_dir_if_needed(src: &Path, dst: &Path) -> Option<String> {
    if src == dst || !src.is_dir() {
        return None;
    }
    let marker = dst.join(MARKER);
    if marker.exists() {
        return None;
    }
    // Never overwrite or merge over an already-active TiyaMusic profile.
    if PROFILE_FILES.iter().any(|name| dst.join(name).exists()) {
        let _ = write_marker(
            &marker,
            src,
            "target profile already populated; migration skipped",
        );
        return Some(format!(
            "migration: existing TiyaMusic data found at {}, leaving legacy {} untouched",
            dst.display(),
            src.display()
        ));
    }

    if let Err(e) = fs::create_dir_all(dst) {
        return Some(format!(
            "migration: could not create {}: {e}",
            dst.display()
        ));
    }
    let mut copied = 0usize;
    let mut errors = Vec::new();
    copy_dir_non_destructive(src, dst, true, &mut copied, &mut errors);

    if errors.is_empty() {
        let _ = write_marker(&marker, src, &format!("copied {copied} files cleanly"));
        Some(format!(
            "migration: preserved {copied} files from {} into {}",
            src.display(),
            dst.display()
        ))
    } else {
        // Leave marker absent on partial failure? Only skip marker if nothing copied; otherwise
        // record partial status so existing settings still load cleanly without loops.
        if copied > 0 {
            let _ = write_marker(
                &marker,
                src,
                &format!("copied {copied} files with {} warnings", errors.len()),
            );
        }
        Some(format!(
            "migration: copied {copied} files from {} ({} warnings: {})",
            src.display(),
            errors.len(),
            errors.join("; ")
        ))
    }
}

fn copy_dir_non_destructive(
    src: &Path,
    dst: &Path,
    is_root: bool,
    copied: &mut usize,
    errors: &mut Vec<String>,
) {
    let entries = match fs::read_dir(src) {
        Ok(rd) => rd,
        Err(e) => {
            errors.push(format!("read {}: {e}", src.display()));
            return;
        }
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if is_root && SKIP_NAMES.iter().any(|skip| *skip == name_str) {
            continue;
        }
        let from = entry.path();
        let to = dst.join(&name);
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir() {
            if let Err(e) = fs::create_dir_all(&to) {
                errors.push(format!("mkdir {}: {e}", to.display()));
                continue;
            }
            copy_dir_non_destructive(&from, &to, false, copied, errors);
        } else if ft.is_file() {
            if to.exists() {
                continue;
            }
            match copy_file_atomic(&from, &to) {
                Ok(()) => *copied += 1,
                Err(e) => errors.push(format!("copy {}: {e}", name_str)),
            }
        }
    }
}

fn copy_file_atomic(from: &Path, to: &Path) -> std::io::Result<()> {
    let tmp = to.with_extension("migrate.tmp");
    let res = fs::copy(from, &tmp).and_then(|_| fs::rename(&tmp, to));
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}

fn write_marker(path: &Path, src: &Path, note: &str) -> std::io::Result<()> {
    let mut f = fs::File::create(path)?;
    writeln!(f, "source={}", src.display())?;
    writeln!(f, "status={note}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("tiyamusic-migrate-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn migrates_legacy_files_without_modifying_source_and_skips_updates_and_logs() {
        let root = scratch("copy");
        let src = root.join("ytm-rs/data");
        let dst = root.join("TiyaMusic/data");
        fs::create_dir_all(src.join("lyrics")).unwrap();
        fs::create_dir_all(src.join("updates")).unwrap();
        fs::write(src.join("app.ron"), "{ \"volume\": \"0.7\" }").unwrap();
        fs::write(src.join("downloads.json"), "{}").unwrap();
        fs::write(src.join("lyrics/abc.json"), "{ \"lines\": [] }").unwrap();
        fs::write(src.join("updates/ytm-rs-setup.exe"), "old-installer").unwrap();
        fs::write(src.join("ytm-rs.log"), "old log").unwrap();
        fs::write(src.join("ytm-rs.prev.log"), "prev log").unwrap();

        let msg = migrate_dir_if_needed(&src, &dst);
        assert!(msg.is_some());
        assert_eq!(
            fs::read_to_string(dst.join("app.ron")).unwrap(),
            "{ \"volume\": \"0.7\" }"
        );
        assert_eq!(
            fs::read_to_string(dst.join("downloads.json")).unwrap(),
            "{}"
        );
        assert_eq!(
            fs::read_to_string(dst.join("lyrics/abc.json")).unwrap(),
            "{ \"lines\": [] }"
        );
        assert!(!dst.join("updates").exists());
        assert!(!dst.join("ytm-rs.log").exists());
        assert!(!dst.join("ytm-rs.prev.log").exists());
        assert!(dst.join(MARKER).exists());
        // Source directory remains completely intact.
        assert!(src.join("app.ron").exists());
        assert!(src.join("updates/ytm-rs-setup.exe").exists());

        // Second run is a clean idempotent no-op.
        assert!(migrate_dir_if_needed(&src, &dst).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn does_not_overwrite_populated_target_profile() {
        let root = scratch("populated");
        let src = root.join("ytm-rs/data");
        let dst = root.join("TiyaMusic/data");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();
        fs::write(src.join("app.ron"), "legacy").unwrap();
        fs::write(dst.join("app.ron"), "current").unwrap();

        let _ = migrate_dir_if_needed(&src, &dst);
        assert_eq!(fs::read_to_string(dst.join("app.ron")).unwrap(), "current");
        assert!(dst.join(MARKER).exists());
        let _ = fs::remove_dir_all(&root);
    }
}
