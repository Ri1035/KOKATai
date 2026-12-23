//! Data directory and file path resolution.

use std::path::{Path, PathBuf};

/// Resolve the data root. Precedence:
/// `--data <dir>` / `--data=<dir>` argument, `KOKATAI_DATA`, then
/// `%LOCALAPPDATA%\KOKATai`, with a local fallback.
pub fn data_root(args: impl IntoIterator<Item = String>) -> PathBuf {
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        if arg == "--data" {
            if let Some(dir) = iter.next() {
                return absolute(PathBuf::from(dir));
            }
        }
        if let Some(dir) = arg.strip_prefix("--data=") {
            if !dir.is_empty() {
                return absolute(PathBuf::from(dir));
            }
        }
    }
    if let Ok(dir) = std::env::var("KOKATAI_DATA") {
        if !dir.trim().is_empty() {
            return absolute(PathBuf::from(dir));
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("KOKATai");
        }
    }
    absolute(PathBuf::from("KOKATaiData"))
}

/// Return an absolute path without requiring the target to exist.
fn absolute(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir().map(|cwd| cwd.join(&path)).unwrap_or(path)
    }
}

pub fn data_db(root: &Path) -> PathBuf {
    root.join("Data").join("data.db")
}

pub fn config_file(root: &Path) -> PathBuf {
    root.join("Data").join("AppConfig.json")
}

pub fn icons_dir(root: &Path) -> PathBuf {
    root.join("AppIcons")
}

pub fn favicons_dir(root: &Path) -> PathBuf {
    root.join("WebFavicons")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_arg_wins() {
        let got = data_root(["--data".to_string(), "C:/tmp/kokatai-test".to_string()]);
        assert_eq!(got, PathBuf::from("C:/tmp/kokatai-test"));
    }

    #[test]
    fn data_arg_with_equals() {
        let got = data_root(["--data=D:/usage".to_string()]);
        assert_eq!(got, PathBuf::from("D:/usage"));
    }

    #[test]
    fn db_lives_under_data_dir() {
        let root = Path::new("X:/root");
        assert_eq!(data_db(root), root.join("Data").join("data.db"));
    }
}
