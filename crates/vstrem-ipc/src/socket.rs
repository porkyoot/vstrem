//! Pure Unix domain socket path resolution (`$XDG_RUNTIME_DIR/vstrem.sock` with `/tmp` fallback).

use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};

/// Default filename of the `vstrem` Unix domain socket.
pub const SOCKET_FILENAME: &str = "vstrem.sock";

/// Default filename for the passive `vstrem-camd` debug Unix domain socket.
pub const CAMD_DEBUG_SOCKET_FILENAME: &str = "vstrem-camd-debug.sock";

fn sanitize_user_label(user_label: Option<&str>) -> String {
    let sanitized: String = user_label
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(
            || "local".to_owned(),
            |u| {
                u.chars()
                    .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
                    .collect()
            },
        );
    if sanitized.is_empty() {
        "local".to_owned()
    } else {
        sanitized
    }
}

/// Resolves the canonical `vstrem` Unix socket path from an optional `XDG_RUNTIME_DIR`
/// and optional user label (e.g., `USER` env var or `"local"` fallback).
#[must_use]
pub fn resolve_socket_path(xdg_runtime_dir: Option<&str>, user_label: Option<&str>) -> PathBuf {
    if let Some(dir) = xdg_runtime_dir.map(str::trim).filter(|s| !s.is_empty()) {
        return PathBuf::from(dir).join(SOCKET_FILENAME);
    }
    let suffix = sanitize_user_label(user_label);
    PathBuf::from(format!("/tmp/vstrem-{suffix}.sock"))
}

/// Resolves the default `vstrem` Unix socket path from the current process environment.
#[must_use]
pub fn default_socket_path() -> PathBuf {
    let xdg = std::env::var("XDG_RUNTIME_DIR").ok();
    let user = std::env::var("USER").ok();
    resolve_socket_path(xdg.as_deref(), user.as_deref())
}

/// Resolves `$XDG_RUNTIME_DIR/vstrem-camd-debug.sock` with `/tmp/vstrem-camd-debug-<user>.sock` fallback.
#[must_use]
pub fn resolve_camd_debug_socket_path(
    xdg_runtime_dir: Option<&str>,
    user_label: Option<&str>,
) -> PathBuf {
    if let Some(dir) = xdg_runtime_dir.map(str::trim).filter(|s| !s.is_empty()) {
        return PathBuf::from(dir).join(CAMD_DEBUG_SOCKET_FILENAME);
    }
    let suffix = sanitize_user_label(user_label);
    PathBuf::from(format!("/tmp/vstrem-camd-debug-{suffix}.sock"))
}

/// Resolves the default `vstrem-camd` debug socket path from the current process environment.
#[must_use]
pub fn default_camd_debug_socket_path() -> PathBuf {
    let xdg = std::env::var("XDG_RUNTIME_DIR").ok();
    let user = std::env::var("USER").ok();
    resolve_camd_debug_socket_path(xdg.as_deref(), user.as_deref())
}

/// Removes any stale Unix socket at `socket_path` (refusing non-socket files) and creates parent dirs.
///
/// # Errors
///
/// Returns [`std::io::Error`] if `socket_path` exists as a non-socket file or filesystem prep fails.
pub fn prepare_unix_socket_path(socket_path: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(socket_path) {
        Ok(meta) => {
            if !meta.file_type().is_socket() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::AlreadyExists,
                    format!(
                        "refusing to remove non-socket path: {}",
                        socket_path.display()
                    ),
                ));
            }
            std::fs::remove_file(socket_path)?;
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    if let Some(parent) = socket_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{
        default_camd_debug_socket_path, default_socket_path, prepare_unix_socket_path,
        resolve_camd_debug_socket_path, resolve_socket_path,
    };

    #[test]
    fn prepare_unix_socket_path_handles_dirs_files_and_stale_sockets() -> std::io::Result<()> {
        let base = std::env::temp_dir().join(format!("vstrem-ipc-sock-{}", std::process::id()));
        if base.exists() {
            std::fs::remove_dir_all(&base)?;
        }
        let nested = base.join("sub").join("test.sock");
        prepare_unix_socket_path(&nested)?;
        assert!(base.join("sub").is_dir());

        std::fs::write(&nested, b"regular")?;
        let err = prepare_unix_socket_path(&nested);
        assert!(matches!(err, Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists));
        std::fs::remove_file(&nested)?;

        let listener = std::os::unix::net::UnixListener::bind(&nested)?;
        drop(listener);
        assert!(nested.exists());
        prepare_unix_socket_path(&nested)?;
        assert!(!nested.exists());

        prepare_unix_socket_path(std::path::Path::new("bare-nonexistent.sock"))?;
        let file_as_parent = base.join("blocker");
        std::fs::write(&file_as_parent, b"file")?;
        let enotdir = prepare_unix_socket_path(&file_as_parent.join("child.sock"));
        assert!(matches!(
            enotdir,
            Err(e) if e.kind() == std::io::ErrorKind::NotADirectory
        ));
        std::fs::remove_dir_all(&base)?;
        Ok(())
    }

    #[test]
    fn resolves_xdg_runtime_dir_and_sanitized_tmp_fallback() {
        assert_eq!(
            resolve_socket_path(Some("/run/user/1000"), Some("alice")),
            PathBuf::from("/run/user/1000/vstrem.sock")
        );
        assert_eq!(
            resolve_camd_debug_socket_path(Some("/run/user/1000"), Some("alice")),
            PathBuf::from("/run/user/1000/vstrem-camd-debug.sock")
        );
        assert_eq!(
            resolve_camd_debug_socket_path(None, Some("bob/..")),
            PathBuf::from("/tmp/vstrem-camd-debug-bob.sock")
        );
        assert!(
            default_camd_debug_socket_path()
                .to_string_lossy()
                .ends_with(".sock")
        );
        assert_eq!(
            resolve_socket_path(Some("   "), Some("alice_01")),
            PathBuf::from("/tmp/vstrem-alice_01.sock")
        );
        assert_eq!(
            resolve_socket_path(None, Some("bob/../../etc")),
            PathBuf::from("/tmp/vstrem-bobetc.sock")
        );
        assert_eq!(
            resolve_socket_path(None, Some("///")),
            PathBuf::from("/tmp/vstrem-local.sock")
        );
        assert_eq!(
            resolve_socket_path(None, None),
            PathBuf::from("/tmp/vstrem-local.sock")
        );
        let default_path = default_socket_path();
        assert!(default_path.to_string_lossy().ends_with(".sock"));
    }
}
