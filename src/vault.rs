//! The notes folder ("vault"): file tree and utilities.

use crate::i18n::{tr};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Node {
    pub name: String,
    pub path: PathBuf,
    pub dir: bool,
    pub children: Vec<Node>,
}

pub struct NoteRef {
    pub name: String,
    pub path: PathBuf,
    /// Relative path with `/`, without extension (e.g. `Class/Networks`).
    pub rel: String,
}

pub struct Vault {
    pub root: PathBuf,
    pub tree: Vec<Node>,
    pub notes: Vec<NoteRef>,
}

fn is_md(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
}

impl Vault {
    pub fn open(root: PathBuf) -> Vault {
        let _ = fs::create_dir_all(&root);
        let mut v = Vault {
            root,
            tree: vec![],
            notes: vec![],
        };
        v.rescan();
        v
    }

    pub fn rescan(&mut self) {
        let mut notes = Vec::new();
        self.tree = scan(&self.root, &self.root, &mut notes);
        notes.sort_by(|a, b| a.rel.to_lowercase().cmp(&b.rel.to_lowercase()));
        self.notes = notes;
    }

    /// Resolves a `[[Note]]`, `[[Folder/Note#section|alias]]` link.
    pub fn resolve(&self, link: &str) -> Option<&NoteRef> {
        let target = link.split('|').next()?.split('#').next()?.trim().to_lowercase();
        if target.is_empty() {
            return None;
        }
        self.notes
            .iter()
            .find(|n| n.rel.to_lowercase() == target)
            .or_else(|| self.notes.iter().find(|n| n.name.to_lowercase() == target))
    }

    pub fn new_note_path(&self, dir: &Path) -> PathBuf {
        let base = tr("Sin título");
        let mut p = dir.join(format!("{base}.md"));
        let mut i = 1;
        while p.exists() {
            p = dir.join(format!("{base} {i}.md"));
            i += 1;
        }
        p
    }

    pub fn rel_path(&self, p: &Path) -> String {
        p.strip_prefix(&self.root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    }
}

fn scan(dir: &Path, root: &Path, notes: &mut Vec<NoteRef>) -> Vec<Node> {
    let Ok(rd) = fs::read_dir(dir) else { return vec![] };
    let mut out = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = e.path();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            let children = scan(&path, root, notes);
            out.push(Node { name, path, dir: true, children });
        } else if ft.is_file() && is_md(&path) {
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .with_extension("")
                .to_string_lossy()
                .replace('\\', "/");
            notes.push(NoteRef { name: stem.clone(), path: path.clone(), rel });
            out.push(Node { name: stem, path, dir: false, children: vec![] });
        }
    }
    out.sort_by(|a, b| {
        b.dir
            .cmp(&a.dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    out
}

/// Reads a note, normalising line endings to `\n`.
pub fn read_note(path: &Path) -> std::io::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(if s.contains('\r') { s.replace("\r\n", "\n").replace('\r', "\n") } else { s })
}

pub fn write_note(path: &Path, text: &str) -> std::io::Result<()> {
    fs::write(path, text)
}

/// File name valid on Mac, Windows and Linux (without extension).
pub fn sanitize_name(s: &str) -> Option<String> {
    let t = s.trim().trim_matches('.').trim();
    if t.is_empty() || t.chars().any(|c| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()) {
        return None;
    }
    Some(t.to_owned())
}
