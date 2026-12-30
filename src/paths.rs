//! Where everything lives: each system's standard data folder.
//!
//! - macOS:   ~/Library/Application Support/NotesApp
//! - Windows: %APPDATA%\NotesApp
//! - Linux:   $XDG_DATA_HOME/notes-app or ~/.local/share/notes-app

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const DEFAULT_REPO: &str = "https://github.com/ByteOwn3r/Notas.git";

/// Reads `NOTES_<name>`, falling back to the old `NOTAS_<name>`.
pub fn env(name: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(format!("NOTES_{name}")).or_else(|| std::env::var_os(format!("NOTAS_{name}")))
}

/// (parent folder, old name, new name)
fn location() -> Option<(PathBuf, &'static str, &'static str)> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|h| (PathBuf::from(h).join("Library/Application Support"), "Notas", "NotesApp"))
    }
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA").map(|h| (PathBuf::from(h), "Notas", "NotesApp"))
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|d| (d, "notas", "notes-app"))
    }
}

/// The data folder. The first time, moves the one used by older versions.
pub fn data_dir() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| location().map(|(base, old, new)| migrate(&base.join(old), &base.join(new))))
        .clone()
}

/// Returns the folder to use. If the move fails, the old one keeps being used.
fn migrate(old: &Path, new: &Path) -> PathBuf {
    let dir = if new.exists() || !old.exists() || std::fs::rename(old, new).is_ok() { new } else { old };
    // Safe to run every time, so an interrupted migration finishes on the next start.
    for (from, to) in [("estado.txt", "state.txt"), ("error-sync.txt", "sync-error.txt")] {
        if dir.join(from).exists() && !dir.join(to).exists() {
            let _ = std::fs::rename(dir.join(from), dir.join(to));
        }
    }
    if dir == new {
        repoint_vaults(&new.join("vaults.txt"), old, new);
    }
    dir.to_path_buf()
}

/// vaults.txt stores absolute paths (second column): point them at the new folder.
fn repoint_vaults(file: &Path, old: &Path, new: &Path) {
    let Ok(text) = std::fs::read_to_string(file) else { return };
    let fixed: String = text
        .lines()
        .map(|line| {
            let mut cols: Vec<String> = line.split('\t').map(str::to_owned).collect();
            if let Some(Ok(rest)) = cols.get(1).map(|p| Path::new(p).strip_prefix(old)) {
                cols[1] = new.join(rest).display().to_string();
            }
            cols.join("\t") + "\n"
        })
        .collect();
    if fixed != text {
        let _ = std::fs::write(file, fixed);
    }
}

/// Accepts `user/repo` or an https/ssh URL. Rejects anything else
/// (smuggled options such as `-x`, or transports such as `ext::` that run commands).
pub fn normalize_repo(input: &str) -> Option<String> {
    let s = input.trim().trim_end_matches('/');
    if s.is_empty() || s.starts_with('-') || s.contains("::") || s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    if ["https://", "ssh://", "git@", "file://"].iter().any(|p| s.starts_with(p)) {
        return Some(s.to_owned());
    }
    let parts: Vec<&str> = s.split('/').collect();
    let ok = |p: &&str| !p.is_empty() && !p.starts_with('.') && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    (parts.len() == 2 && parts.iter().all(ok))
        .then(|| format!("https://github.com/{}/{}.git", parts[0], parts[1].trim_end_matches(".git")))
}

/// Each repo gets its own folder, so switching never mixes notes.
pub fn repo_dir(url: &str) -> PathBuf {
    let clean = url.trim_end_matches('/').trim_end_matches(".git");
    let mut last: Vec<&str> = clean.rsplit(['/', ':']).take(2).collect();
    last.reverse();
    let slug: String = last
        .join("-")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || "-_".contains(c) { c } else { '_' })
        .collect();
    data_dir().unwrap_or_else(|| PathBuf::from(".")).join("repos").join(slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_data_folder_is_migrated() {
        let base = std::env::temp_dir().join(format!("notes-mig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (old, new) = (base.join("Notas"), base.join("NotesApp"));
        std::fs::create_dir_all(old.join("repos/a")).unwrap();
        std::fs::write(old.join("repos/a/n.md"), "x").unwrap();
        std::fs::write(old.join("estado.txt"), "theme=nord\n").unwrap();
        let inside = old.join("repos").join("a");
        std::fs::write(old.join("vaults.txt"), format!("A\t{}\t1\t0\t\nB\t/elsewhere\t0\t0\t\n", inside.display())).unwrap();
        for _ in 0..2 {
            assert_eq!(migrate(&old, &new), new);
        }
        assert!(!old.exists() && new.join("repos/a/n.md").exists() && new.join("state.txt").exists());
        let v = std::fs::read_to_string(new.join("vaults.txt")).unwrap();
        assert!(v.contains(&new.join("repos").join("a").display().to_string()) && v.contains("/elsewhere"), "{v}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn repo_input_is_validated() {
        assert_eq!(normalize_repo("ByteOwn3r/Notas").as_deref(), Some(DEFAULT_REPO));
        assert_eq!(normalize_repo(DEFAULT_REPO).as_deref(), Some(DEFAULT_REPO));
        assert!(normalize_repo("git@github.com:a/b.git").is_some());
        for bad in ["", "-upload-pack=x", "ext::sh -c id", "../x", "a/b/c", "hola"] {
            assert!(normalize_repo(bad).is_none(), "{bad}");
        }
        assert!(repo_dir(DEFAULT_REPO).ends_with("repos/ByteOwn3r-Notas"));
        assert!(repo_dir("git@github.com:ByteOwn3r/Notas.git").ends_with("repos/ByteOwn3r-Notas"));
    }
}
