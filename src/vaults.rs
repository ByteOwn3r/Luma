//! Vault list: each one without git, with local git, or with git and pushed to GitHub.

use crate::paths;
use crate::sync::Mode;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct VaultCfg {
    pub name: String,
    pub path: PathBuf,
    pub git: bool,
    pub push: bool,
    pub remote: String,
}

impl VaultCfg {
    pub fn mode(&self) -> Mode {
        match (self.git, self.push) {
            (false, _) => Mode::Off,
            (true, false) => Mode::Local,
            (true, true) => Mode::Remote(self.remote.clone()),
        }
    }

    fn line(&self) -> String {
        format!("{}\t{}\t{}\t{}\t{}", self.name, self.path.display(), self.git as u8, self.push as u8, self.remote)
    }

    fn parse(l: &str) -> Option<VaultCfg> {
        let f: Vec<&str> = l.split('\t').collect();
        (f.len() == 5).then(|| VaultCfg {
            name: f[0].into(),
            path: f[1].into(),
            git: f[2] == "1",
            push: f[3] == "1",
            remote: f[4].into(),
        })
    }
}

fn file() -> Option<PathBuf> {
    paths::data_dir().map(|d| d.join("vaults.txt"))
}

/// Reads the list; the first time creates a vault linked to the repo you were already using.
pub fn load(old_repo: Option<&str>) -> Vec<VaultCfg> {
    let list: Vec<VaultCfg> = file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .map(|t| t.lines().filter_map(VaultCfg::parse).collect())
        .unwrap_or_default();
    if !list.is_empty() {
        return list;
    }
    let url = old_repo.and_then(paths::normalize_repo).unwrap_or_else(|| paths::DEFAULT_REPO.into());
    vec![VaultCfg { name: "Notas".into(), path: paths::repo_dir(&url), git: true, push: true, remote: url }]
}

pub fn save(list: &[VaultCfg]) {
    let Some(f) = file() else { return };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let text: String = list.iter().map(|v| v.line() + "\n").collect();
    let _ = std::fs::write(f, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_roundtrip_and_modes() {
        let mut v = VaultCfg { name: "Clase".into(), path: "/a b/c".into(), git: true, push: false, remote: String::new() };
        assert_eq!(VaultCfg::parse(&v.line()), Some(v.clone()));
        assert_eq!(v.mode(), Mode::Local);
        v.git = false;
        v.push = true;
        assert_eq!(v.mode(), Mode::Off);
    }
}
