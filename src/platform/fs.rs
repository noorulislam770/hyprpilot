//! Cross-platform file permissions, private writes, and atomic executable replacement.

use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::Path;

/// Appends `.exe` on Windows and returns `base` unchanged on Unix.
pub fn binary_filename(base: &str) -> String {
    #[cfg(windows)]
    {
        format!("{base}.exe")
    }
    #[cfg(not(windows))]
    {
        base.to_string()
    }
}

/// Restricts a directory to owner-only (`0o700`) on Unix; no-op on Windows.
pub fn set_private_dir_perms(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

/// Restricts a file to owner-only (`0o600`) on Unix; no-op on Windows.
pub fn set_private_file_perms(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

/// Marks a file executable (`0o755`) on Unix; no-op on Windows.
pub fn set_executable_perms(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
            .with_context(|| format!("failed to chmod +x {}", path.display()))?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

/// Writes `content` to `path` with owner-only (`0o600`) permissions on Unix.
pub fn write_private_file(path: &Path, content: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory {}", parent.display()))?;
    }
    #[cfg(unix)]
    let mut file = {
        use std::os::unix::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
            .with_context(|| format!("failed to open {} for private write", path.display()))?
    };
    #[cfg(not(unix))]
    let mut file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .with_context(|| format!("failed to open {} for write", path.display()))?;

    file.write_all(content)
        .with_context(|| format!("failed to write {}", path.display()))?;
    set_private_file_perms(path);
    Ok(())
}

/// Creates a private (`0o600` on Unix) backup copy of `src` at `dst`.
pub fn copy_private_backup(src: &Path, dst: &Path) -> Result<()> {
    let bytes = fs::read(src).with_context(|| format!("failed to read {}", src.display()))?;
    write_private_file(dst, &bytes)
}

/// Atomically installs `src` over `dst` (safe even when `dst` is a currently running executable).
pub fn atomic_replace_file(src: &Path, dst: &Path, executable: bool) -> Result<()> {
    let parent = dst.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)
        .with_context(|| format!("failed to create directory {}", parent.display()))?;
    let file_name = dst
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("binary");

    #[cfg(unix)]
    {
        let staging = parent.join(format!(".{file_name}.new.{}", std::process::id()));
        fs::copy(src, &staging)
            .with_context(|| format!("failed to stage {} -> {}", src.display(), staging.display()))?;
        if executable {
            set_executable_perms(&staging)?;
        } else {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&staging, fs::Permissions::from_mode(0o644));
        }
        fs::rename(&staging, dst).with_context(|| {
            let _ = fs::remove_file(&staging);
            format!("failed to replace {}", dst.display())
        })?;
        Ok(())
    }

    #[cfg(not(unix))]
    {
        let _ = executable;
        // On Windows, a running `.exe` cannot be directly overwritten, but it CAN be renamed aside.
        let backup = parent.join(format!(".{file_name}.old.{}", std::process::id()));
        let had_existing = dst.exists();
        if had_existing {
            let _ = fs::remove_file(&backup);
            fs::rename(dst, &backup).with_context(|| {
                format!(
                    "failed to move running executable {} aside to {}",
                    dst.display(),
                    backup.display()
                )
            })?;
        }
        if let Err(err) = fs::copy(src, dst) {
            if had_existing {
                let _ = fs::rename(&backup, dst);
            }
            return Err(err).with_context(|| {
                format!("failed to copy {} -> {}", src.display(), dst.display())
            });
        }
        // Best-effort cleanup; if the old binary is still running, it will be cleaned up next time.
        let _ = fs::remove_file(&backup);
        Ok(())
    }
}
