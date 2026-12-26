//! Model-storage plumbing: omp keeps local model files under `<agent>/cache/tiny-models`
//! and speech runtimes under `<agent>/cache/stt-runtime`. Nyx redirects those cache
//! directories into its own model root (default `~/.nyx/models`) so downloaded models
//! are easy to find and manage without moving omp's agent directory or sessions.

use crate::config;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const LINK_NAMES: [&str; 2] = ["tiny-models", "stt-runtime"];

pub fn default_model_dir() -> PathBuf {
    config::nyx_dir().join("models")
}

/// Resolve a user-provided model directory. Empty means the default (`~/.nyx/models`).
/// `~` expands to the home directory and relative paths are resolved from home.
pub fn resolve_model_dir(raw: &str) -> PathBuf {
    if raw.trim().is_empty() {
        return default_model_dir();
    }
    resolve_model_dir_in(raw, &config::home_dir())
}

fn resolve_model_dir_in(raw: &str, home: &Path) -> PathBuf {
    let raw = raw.trim();
    if raw.is_empty() {
        return home.join(".nyx").join("models");
    }
    if raw == "~" {
        return home.to_path_buf();
    }
    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        return home.join(rest);
    }
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        path
    } else {
        home.join(path)
    }
}

/// Short, readable display form for paths inside the home directory.
pub fn display_path(path: &Path) -> String {
    let home = config::home_dir();
    if let Ok(rel) = path.strip_prefix(&home) {
        if rel.as_os_str().is_empty() {
            return "~".into();
        }
        return format!("~/{}", rel.to_string_lossy().replace('\\', "/"));
    }
    config::pretty_path(path)
}

/// Make omp's model/runtime cache directories point at `model_dir`.
///
/// Existing real cache directories are migrated into the model root. If a cache
/// directory is already redirected to another model root, its contents are moved
/// to the new root when possible. Links are idempotent; calling this repeatedly is
/// cheap once everything is configured.
pub fn ensure_links(agent_dir: &Path, model_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(model_dir)
        .map_err(|e| format!("create model directory {}: {e}", model_dir.display()))?;
    let cache = agent_dir.join("cache");
    fs::create_dir_all(&cache)
        .map_err(|e| format!("create omp cache {}: {e}", cache.display()))?;

    for name in LINK_NAMES {
        let target = model_dir.join(name);
        fs::create_dir_all(&target)
            .map_err(|e| format!("create {}: {e}", target.display()))?;
        let link = cache.join(name);

        if let Some(old_target) = read_link_target(&link) {
            if same_path(&old_target, &target) {
                continue;
            }
            remove_link(&link)?;
            if old_target.is_dir() {
                let _ = migrate_dir_contents(&old_target, &target);
            }
            create_dir_link(&target, &link)?;
            continue;
        }

        if link.exists() {
            if target_is_empty(&target) {
                // Replace the empty destination with the complete existing cache dir.
                let _ = fs::remove_dir(&target);
                if move_path(&link, &target).is_err() {
                    fs::create_dir_all(&target)
                        .map_err(|e| format!("create {}: {e}", target.display()))?;
                    migrate_dir_contents(&link, &target)?;
                    if link.exists() {
                        let backup = backup_path(&cache, name);
                        fs::rename(&link, &backup).map_err(|e| {
                            format!("move old cache {}: {e}", link.display())
                        })?;
                    }
                }
            } else {
                migrate_dir_contents(&link, &target)?;
                if link.exists() {
                    let backup = backup_path(&cache, name);
                    fs::rename(&link, &backup).map_err(|e| {
                        format!("move old cache {}: {e}", link.display())
                    })?;
                }
            }
            create_dir_link(&target, &link)?;
            continue;
        }

        create_dir_link(&target, &link)?;
    }
    Ok(())
}

fn link_target(path: &Path) -> Option<PathBuf> {
    fs::read_link(path).ok().map(|p| {
        if p.is_absolute() {
            p
        } else {
            path.parent().unwrap_or_else(|| Path::new(".")).join(p)
        }
    })
}

// Keep the helper name used above explicit; on Windows `read_link` also resolves junctions.
fn read_link_target(path: &Path) -> Option<PathBuf> {
    link_target(path)
}

fn same_path(a: &Path, b: &Path) -> bool {
    let ca = fs::canonicalize(a).unwrap_or_else(|_| a.to_path_buf());
    let cb = fs::canonicalize(b).unwrap_or_else(|_| b.to_path_buf());
    if cfg!(windows) {
        ca.to_string_lossy().eq_ignore_ascii_case(&cb.to_string_lossy())
    } else {
        ca == cb
    }
}

fn target_is_empty(path: &Path) -> bool {
    fs::read_dir(path)
        .map(|mut it| it.next().is_none())
        .unwrap_or(false)
}

fn backup_path(cache: &Path, name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    cache.join(format!("{name}.omp-cache-backup-{stamp}"))
}

fn migrate_dir_contents(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("create {}: {e}", dst.display()))?;
    let entries = match fs::read_dir(src) {
        Ok(entries) => entries,
        Err(_) => return Ok(()),
    };
    for entry in entries.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if !to.exists() {
            move_path(&from, &to)?;
        } else if from.is_dir() && to.is_dir() {
            migrate_dir_contents(&from, &to)?;
        }
        // Conflicting files are left in the old location so no data is overwritten.
    }
    let empty = fs::read_dir(src).map(|mut it| it.next().is_none()).unwrap_or(false);
    if empty {
        let _ = fs::remove_dir(src);
    }
    Ok(())
}

fn move_path(src: &Path, dst: &Path) -> Result<(), String> {
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    // Fall back to copy+delete when the destination is on another filesystem.
    copy_path(src, dst)?;
    if src.is_dir() {
        fs::remove_dir_all(src).map_err(|e| format!("remove {}: {e}", src.display()))?;
    } else {
        fs::remove_file(src).map_err(|e| format!("remove {}: {e}", src.display()))?;
    }
    Ok(())
}

fn copy_path(src: &Path, dst: &Path) -> Result<(), String> {
    if src.is_dir() {
        fs::create_dir_all(dst).map_err(|e| format!("create {}: {e}", dst.display()))?;
        for entry in fs::read_dir(src).map_err(|e| format!("read {}: {e}", src.display()))? {
            let entry = entry.map_err(|e| format!("read {}: {e}", src.display()))?;
            copy_path(&entry.path(), &dst.join(entry.file_name()))?;
        }
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        fs::copy(src, dst).map_err(|e| format!("copy {} -> {}: {e}", src.display(), dst.display()))?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn create_dir_link(target: &Path, link: &Path) -> Result<(), String> {
    std::os::unix::fs::symlink(target, link)
        .map_err(|e| format!("link {} -> {}: {e}", link.display(), target.display()))
}

#[cfg(windows)]
fn create_dir_link(target: &Path, link: &Path) -> Result<(), String> {
    use std::process::Command;
    // Directory junctions work without elevation; symlinks often require Developer Mode.
    let mut cmd = Command::new("cmd");
    cmd.args(["/C", "mklink", "/J"]).arg(link).arg(target);
    crate::omp::hide_console(&mut cmd);
    let out = cmd.output().map_err(|e| format!("mklink /J: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let msg = String::from_utf8_lossy(&out.stderr);
    let msg = msg.trim();
    Err(format!(
        "link {} -> {}: {}",
        link.display(),
        target.display(),
        if msg.is_empty() { "mklink /J failed" } else { msg }
    ))
}

#[cfg(windows)]
fn remove_link(path: &Path) -> Result<(), String> {
    // Directory junctions and directory symlinks are removed with remove_dir; never recurse.
    fs::remove_dir(path)
        .or_else(|_| fs::remove_file(path))
        .map_err(|e| format!("remove link {}: {e}", path.display()))
}

#[cfg(not(windows))]
fn remove_link(path: &Path) -> Result<(), String> {
    fs::remove_file(path).map_err(|e| format!("remove link {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_default_home_tilde_and_relative_paths() {
        let home = Path::new("/home/nyx");
        assert_eq!(resolve_model_dir_in("", home), home.join(".nyx").join("models"));
        assert_eq!(resolve_model_dir_in("~/.nyx/models", home), home.join(".nyx").join("models"));
        assert_eq!(resolve_model_dir_in("~/models/../models2", home), home.join("models/../models2"));
        assert_eq!(resolve_model_dir_in("models", home), home.join("models"));
        assert_eq!(resolve_model_dir_in("/tmp/models", home), PathBuf::from("/tmp/models"));
    }

    #[test]
    fn display_path_shortens_home_paths() {
        let home = config::home_dir();
        let p = home.join(".nyx").join("models");
        assert_eq!(display_path(&p), "~/.nyx/models");
    }

    #[test]
    fn migrates_existing_cache_and_creates_links() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("nyx-model-store-{}-{stamp}", std::process::id()));
        let agent = root.join("agent");
        let models = root.join("models");
        let old = agent.join("cache").join("tiny-models").join("old-model");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("weights.bin"), b"model").unwrap();
        ensure_links(&agent, &models).unwrap();
        assert_eq!(std::fs::read(models.join("tiny-models/old-model/weights.bin")).unwrap(), b"model");
        assert!(read_link_target(&agent.join("cache").join("tiny-models")).is_some());
        assert!(read_link_target(&agent.join("cache").join("stt-runtime")).is_some());
        // Idempotent.
        ensure_links(&agent, &models).unwrap();
        // Change model root and make sure existing files are carried over.
        let models2 = root.join("models2");
        ensure_links(&agent, &models2).unwrap();
        assert_eq!(std::fs::read(models2.join("tiny-models/old-model/weights.bin")).unwrap(), b"model");
        assert!(same_path(&read_link_target(&agent.join("cache").join("tiny-models")).unwrap(), &models2.join("tiny-models")));
        let _ = std::fs::remove_dir_all(&root);
    }
}
