//! Per-plug credential file, kept at `~/.trout/<IP or hostname>/config`.
//!
//! The file holds `key=value` lines:
//!
//! ```text
//! username=you@example.com
//! password=your-tapo-password
//! ```
//!
//! Blank lines and lines starting with `#` are ignored. On Unix the directory
//! is created with mode 0700 and the file with mode 0600, so only the owner can
//! read it.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

/// Directory under the home directory that holds one folder per plug.
const CONFIG_DIR: &str = ".trout";
/// File name inside each plug's folder.
const CONFIG_FILE: &str = "config";

/// Credentials read from a config file. Either field may be missing.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Stored {
    pub username: Option<String>,
    pub password: Option<String>,
}

/// Returns `<home>/.trout/<host>/config`.
///
/// `host` becomes a directory name, so it must not be empty, must not be `.` or
/// `..`, and must not contain a path separator.
pub fn config_path(home: &Path, host: &str) -> Result<PathBuf, String> {
    let unsafe_name = host.is_empty()
        || host == "."
        || host == ".."
        || host.contains(['/', '\\', '\0']);
    if unsafe_name {
        return Err(format!(
            "invalid --ip value `{host}`: use an IP address or hostname"
        ));
    }
    Ok(home.join(CONFIG_DIR).join(host).join(CONFIG_FILE))
}

/// Parses the `key=value` lines of a config file. Empty values count as missing.
pub fn parse(text: &str) -> Stored {
    let mut stored = Stored::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match key.trim() {
                "username" => stored.username = Some(value.to_string()),
                "password" => stored.password = Some(value.to_string()),
                _ => {}
            }
        }
    }
    stored
}

/// Reads the config file. Returns `Ok(None)` when the file does not exist.
pub fn load(path: &Path) -> Result<Option<Stored>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(parse(&text))),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("cannot read {}: {err}", path.display())),
    }
}

/// Creates the config file with the given credentials.
///
/// Fails if the file already exists, so an existing file is never overwritten.
pub fn save(path: &Path, username: &str, password: &str) -> Result<(), String> {
    if username.contains(['\n', '\r']) || password.contains(['\n', '\r']) {
        return Err("username and password must not contain line breaks".to_string());
    }
    let dir = path
        .parent()
        .ok_or_else(|| format!("invalid config path {}", path.display()))?;
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(|err| format!("cannot create {}: {err}", dir.display()))?;

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|err| format!("cannot create {}: {err}", path.display()))?;
    writeln!(file, "username={username}")
        .and_then(|()| writeln!(file, "password={password}"))
        .map_err(|err| format!("cannot write {}: {err}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("trout-{name}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn path_uses_host_under_trout_directory() {
        let path = config_path(Path::new("/home/u"), "192.168.11.86").unwrap();
        assert_eq!(path, PathBuf::from("/home/u/.trout/192.168.11.86/config"));
    }

    #[test]
    fn path_accepts_hostname() {
        let path = config_path(Path::new("/home/u"), "plug.lan").unwrap();
        assert_eq!(path, PathBuf::from("/home/u/.trout/plug.lan/config"));
    }

    #[test]
    fn path_rejects_names_that_escape_the_directory() {
        for host in ["", ".", "..", "../etc", "a/b", "a\\b"] {
            assert!(config_path(Path::new("/home/u"), host).is_err(), "{host:?}");
        }
    }

    #[test]
    fn parse_reads_username_and_password() {
        let stored = parse("# comment\nusername = you@example.com\npassword=pa=ss\n");
        assert_eq!(stored.username.as_deref(), Some("you@example.com"));
        assert_eq!(stored.password.as_deref(), Some("pa=ss"));
    }

    #[test]
    fn parse_treats_empty_values_as_missing() {
        let stored = parse("username=\npassword=secret\n");
        assert_eq!(stored.username, None);
        assert_eq!(stored.password.as_deref(), Some("secret"));
    }

    #[test]
    fn load_returns_none_for_missing_file() {
        let dir = scratch_dir("missing");
        assert_eq!(load(&dir.join("config")).unwrap(), None);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn save_then_load_round_trips_with_private_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = scratch_dir("save");
        let path = dir.join("192.168.11.86").join("config");
        save(&path, "you@example.com", "secret").unwrap();

        let stored = load(&path).unwrap().unwrap();
        assert_eq!(stored.username.as_deref(), Some("you@example.com"));
        assert_eq!(stored.password.as_deref(), Some("secret"));

        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let dir_mode = fs::metadata(path.parent().unwrap()).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn save_never_overwrites_an_existing_file() {
        let dir = scratch_dir("overwrite");
        let path = dir.join("config");
        save(&path, "first@example.com", "one").unwrap();
        assert!(save(&path, "second@example.com", "two").is_err());
        let stored = load(&path).unwrap().unwrap();
        assert_eq!(stored.username.as_deref(), Some("first@example.com"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn save_rejects_line_breaks() {
        let dir = scratch_dir("newline");
        assert!(save(&dir.join("config"), "a\nb", "secret").is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
