//! Pure Unix domain socket path resolution (`$XDG_RUNTIME_DIR/vstrem.sock` with `/tmp` fallback).

use std::path::PathBuf;

/// Default filename of the `vstrem` Unix domain socket.
pub const SOCKET_FILENAME: &str = "vstrem.sock";

/// Resolves the canonical `vstrem` Unix socket path from an optional `XDG_RUNTIME_DIR`
/// and optional user label (e.g., `USER` env var or `"local"` fallback).
#[must_use]
pub fn resolve_socket_path(xdg_runtime_dir: Option<&str>, user_label: Option<&str>) -> PathBuf {
    if let Some(dir) = xdg_runtime_dir.map(str::trim).filter(|s| !s.is_empty()) {
        return PathBuf::from(dir).join(SOCKET_FILENAME);
    }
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
    let suffix = if sanitized.is_empty() {
        "local"
    } else {
        sanitized.as_str()
    };
    PathBuf::from(format!("/tmp/vstrem-{suffix}.sock"))
}

/// Resolves the default `vstrem` Unix socket path from the current process environment.
#[must_use]
pub fn default_socket_path() -> PathBuf {
    let xdg = std::env::var("XDG_RUNTIME_DIR").ok();
    let user = std::env::var("USER").ok();
    resolve_socket_path(xdg.as_deref(), user.as_deref())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{default_socket_path, resolve_socket_path};

    #[test]
    fn resolves_xdg_runtime_dir_and_sanitized_tmp_fallback() {
        assert_eq!(
            resolve_socket_path(Some("/run/user/1000"), Some("alice")),
            PathBuf::from("/run/user/1000/vstrem.sock")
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
