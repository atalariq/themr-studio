//! The optional `--file`: atomic writes that keep the file's place and mode,
//! and one backup of what the session started from.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use themr_engine::{Palette, to_native_json};

use super::generate_token;

pub(super) struct PaletteFile {
    path: PathBuf,
    backed_up: AtomicBool,
}

impl PaletteFile {
    pub(super) fn new(path: PathBuf) -> Self {
        Self {
            path,
            backed_up: AtomicBool::new(false),
        }
    }

    pub(super) fn write(&self, palette: &Palette) -> Result<(), String> {
        let content = to_native_json(palette);
        let existing = std::fs::read(&self.path).ok();
        if existing.as_deref() == Some(content.as_bytes()) {
            return Ok(());
        }
        if let Some(original) = existing
            && !self.backed_up.load(Ordering::Relaxed)
        {
            let backup = backup_path(&self.path);
            std::fs::write(&backup, original)
                .map_err(|e| format!("cannot write the backup {}: {e}", backup.display()))?;
        }
        write_atomic(&self.path, &content)?;
        // Later writes replace this session's own output, not the owner's file.
        self.backed_up.store(true, Ordering::Relaxed);
        Ok(())
    }
}

pub(super) fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    name.into()
}

/// Write a sibling temp file, then rename it over `path`. A symlink keeps
/// pointing at its target, and an existing file keeps its permissions.
fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let path = &std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("cannot create parent dir for {}: {e}", path.display()))?;
    let stem = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("palette.json");
    // `create_new` refuses a name that already exists, a planted link included.
    let tmp_path = parent.join(format!(".{stem}.themr.{}.tmp", generate_token()));
    let result = (|| {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        if let Ok(existing) = std::fs::metadata(path)
            && existing.is_file()
        {
            file.set_permissions(existing.permissions())?;
        }
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp_path, path)
    })();
    result.map_err(|e: std::io::Error| {
        let _ = std::fs::remove_file(&tmp_path);
        format!("cannot write {}: {e}", path.display())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use themr_engine::preset;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("themr-file-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_first_write_keeps_a_backup_of_the_original() {
        let dir = scratch("backup");
        let path = dir.join("p.json");
        std::fs::write(&path, "original").unwrap();
        let file = PaletteFile::new(path.clone());
        file.write(&preset("Nord").unwrap()).unwrap();
        file.write(&preset("Dracula").unwrap()).unwrap();
        let backup = std::fs::read_to_string(backup_path(&path)).unwrap();
        assert_eq!(backup, "original");
        let now = std::fs::read_to_string(&path).unwrap();
        assert!(now.contains("Dracula"));
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            2,
            "no temp file left"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_and_its_targets_mode_survive_a_write() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = scratch("symlink");
        let (target, link) = (dir.join("real.json"), dir.join("link.json"));
        std::fs::write(&target, "x").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640)).unwrap();
        symlink(&target, &link).unwrap();
        PaletteFile::new(link.clone())
            .write(&preset("Nord").unwrap())
            .unwrap();
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
        assert!(std::fs::read_to_string(&target).unwrap().contains("Nord"));
        let mode = std::fs::metadata(&target).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
