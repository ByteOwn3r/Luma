//! Git sync on its own thread: it never blocks the interface.
//!
//! Uses the system `git` (so your credentials are reused: Keychain, SSH, GCM...).

use crate::i18n::{tr, trf};
use eframe::egui;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    /// Plain folder, no git.
    Off,
    /// Local history: commits only.
    Local,
    /// Commit + pull + push. Empty URL = use the existing `origin`.
    Remote(String),
}

#[derive(Clone, Debug)]
pub enum Status {
    NoRepo,
    Idle,
    Working(&'static str),
    Ok(Instant),
    Error(String),
    /// Notes changed on both sides: resolved from the app.
    Conflict(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Conflict {
    pub path: String,
    /// `None` = deleted on that side.
    pub mine: Option<String>,
    pub theirs: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Mine,
    Theirs,
    Both,
}

pub struct Shared {
    pub status: Mutex<Status>,
    /// Set when a pull has brought new changes to disk.
    pub remote_changed: AtomicBool,
    pub conflicts: Mutex<Vec<Conflict>>,
    /// Set when new conflicts appear.
    pub conflicts_found: AtomicBool,
}

enum Cmd {
    Pull,
    Push,
    Resolve(Vec<(Conflict, Choice)>),
}

pub struct GitSync {
    tx: mpsc::Sender<Cmd>,
    pub shared: Arc<Shared>,
}

impl GitSync {
    pub fn start(dir: PathBuf, mode: Mode, ctx: egui::Context) -> GitSync {
        let (tx, rx) = mpsc::channel();
        let initial = if mode == Mode::Off { Status::NoRepo } else { Status::Idle };
        let shared = Arc::new(Shared {
            status: Mutex::new(initial),
            remote_changed: AtomicBool::new(false),
            conflicts: Mutex::new(vec![]),
            conflicts_found: AtomicBool::new(false),
        });
        let sh = shared.clone();
        std::thread::Builder::new()
            .name("git-sync".into())
            .spawn(move || worker(rx, dir, mode, sh, ctx))
            .expect("no se pudo crear el hilo de sync");
        GitSync { tx, shared }
    }

    pub fn status(&self) -> Status {
        self.shared.status.lock().unwrap().clone()
    }

    pub fn pull(&self) {
        let _ = self.tx.send(Cmd::Pull);
    }

    pub fn resolve(&self, choices: Vec<(Conflict, Choice)>) {
        let _ = self.tx.send(Cmd::Resolve(choices));
    }

    pub fn push(&self) {
        let _ = self.tx.send(Cmd::Push);
    }

}

fn worker(rx: mpsc::Receiver<Cmd>, dir: PathBuf, mode: Mode, sh: Arc<Shared>, ctx: egui::Context) {
    let set = |s: Status| {
        *sh.status.lock().unwrap() = s;
        ctx.request_repaint();
    };
    while let Ok(first) = rx.recv() {
        let (mut push, mut choices) = (false, None);
        let mut next = Some(first);
        while let Some(c) = next {
            match c {
                Cmd::Pull => {}
                Cmd::Push => push = true,
                Cmd::Resolve(c) => choices = Some(c),
            }
            next = rx.try_recv().ok();
        }
        if mode == Mode::Off {
            continue;
        }
        set(Status::Working(if push { tr("Sincronizando…") } else { tr("Actualizando…") }));
        let result = match choices {
            Some(c) => resolve(&dir, &c).map(|_| true),
            None => sync(&dir, &mode, push),
        };
        match result {
            Ok(changed) => {
                if changed {
                    sh.remote_changed.store(true, Ordering::SeqCst);
                }
                sh.conflicts.lock().unwrap().clear();
                set(Status::Ok(Instant::now()));
            }
            Err(e) => {
                let found = match mode {
                    Mode::Remote(_) => find_conflicts(&dir).unwrap_or_default(),
                    _ => vec![],
                };
                if found.is_empty() {
                    set(Status::Error(e));
                } else {
                    let n = found.len();
                    *sh.conflicts.lock().unwrap() = found;
                    sh.conflicts_found.store(true, Ordering::SeqCst);
                    set(Status::Conflict(n));
                }
            }
        }
    }
}

fn lock(dir: &Path) -> Result<std::fs::File, String> {
    let f = std::fs::File::create(dir.join(".git").join("notes.lock")).map_err(|e| e.to_string())?;
    f.lock().map_err(|e| e.to_string())?;
    Ok(f)
}

/// Trial merge with the remote. Leaves the merge half done: the caller finishes or aborts it.
fn trial_merge(dir: &Path) -> Result<Vec<Conflict>, String> {
    let t = Duration::from_secs(60);
    run(dir, &["fetch", "--quiet"], t)?;
    let merged = run(dir, &["merge", "--no-commit", "--no-ff", "--quiet", "@{u}"], t);
    let list = run(dir, &["diff", "--name-only", "--diff-filter=U", "-z"], t)?;
    let found: Vec<Conflict> = list
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(|p| Conflict {
            path: p.to_owned(),
            mine: run(dir, &["show", &format!(":2:{p}")], t).ok(),
            theirs: run(dir, &["show", &format!(":3:{p}")], t).ok(),
        })
        .collect();
    match merged {
        Err(e) if found.is_empty() => Err(e),
        _ => Ok(found),
    }
}

fn abort_merge(dir: &Path) {
    let _ = run(dir, &["merge", "--abort"], Duration::from_secs(20));
}

pub fn find_conflicts(dir: &Path) -> Result<Vec<Conflict>, String> {
    let _lock = lock(dir)?;
    commit(dir)?;
    let found = trial_merge(dir);
    abort_merge(dir);
    found
}

/// Applies the choices and pushes. If the remote changed since they were shown, touches nothing.
pub fn resolve(dir: &Path, choices: &[(Conflict, Choice)]) -> Result<(), String> {
    let _lock = lock(dir)?;
    commit(dir)?;
    let t = Duration::from_secs(60);
    let result = (|| {
        for c in trial_merge(dir)? {
            let Some((_, choice)) = choices.iter().find(|(seen, _)| *seen == c) else {
                return Err(tr("las notas han vuelto a cambiar; revisa otra vez").to_owned());
            };
            let md = c.path.to_lowercase().ends_with(".md");
            let side = match (choice, &c.mine, &c.theirs) {
                (Choice::Both, Some(a), Some(b)) if md => {
                    std::fs::write(dir.join(&c.path), format!("{}\n\n---\n\n{}", a.trim_end(), b)).map_err(|e| e.to_string())?;
                    None
                }
                (Choice::Theirs, _, theirs) => Some(("--theirs", theirs.is_some())),
                (Choice::Both, None, _) => Some(("--theirs", true)),
                (_, mine, _) => Some(("--ours", mine.is_some())),
            };
            if let Some((flag, exists)) = side {
                if exists {
                    run(dir, &["--literal-pathspecs", "checkout", flag, "--", &c.path], t)?;
                } else {
                    run(dir, &["--literal-pathspecs", "rm", "--quiet", "--force", "--", &c.path], t)?;
                }
            }
        }
        run(dir, &["add", "-A"], t)?;
        if dir.join(".git").join("MERGE_HEAD").exists() {
            run(dir, &["commit", "--quiet", "-m", "resolve conflict"], t)?;
        }
        Ok(())
    })();
    if result.is_err() {
        abort_merge(dir);
        return result;
    }
    run(dir, &["push", "--quiet"], t).map(|_| ()).map_err(|e| trf("push falló: {}", &[&e]))
}

/// One full sync. A file lock keeps the app and the background push process
/// from touching the same repo at once.
pub fn sync(dir: &Path, mode: &Mode, push: bool) -> Result<bool, String> {
    if *mode == Mode::Off {
        return Ok(false);
    }
    let fresh = prepare(dir, mode)?;
    let lock = std::fs::File::create(dir.join(".git").join("notes.lock")).map_err(|e| e.to_string())?;
    lock.lock().map_err(|e| e.to_string())?;
    let changed = match mode {
        Mode::Off => false,
        Mode::Local => {
            if push {
                commit(dir)?;
            }
            false
        }
        Mode::Remote(_) if push => push_flow(dir)?,
        Mode::Remote(_) => {
            commit(dir)?;
            pull_flow(dir)?
        }
    };
    Ok(changed || fresh)
}

fn same_repo(a: &str, b: &str) -> bool {
    let n = |s: &str| s.trim_end_matches('/').trim_end_matches(".git").to_lowercase();
    n(a) == n(b)
}

/// Gets the folder ready: clones or initialises the repo and sets `origin`.
/// Returns true if it has just cloned.
fn prepare(dir: &Path, mode: &Mode) -> Result<bool, String> {
    let url = match mode {
        Mode::Remote(u) => u.as_str(),
        _ => "",
    };
    let t = Duration::from_secs(300);
    let mut cloned = false;
    if !dir.join(".git").exists() {
        let empty = std::fs::read_dir(dir).is_ok_and(|mut d| d.next().is_none());
        if !url.is_empty() && empty {
            run(dir, &["clone", "--quiet", "--", url, "."], t).map_err(|e| trf("No se pudo clonar: {}", &[&e]))?;
            cloned = true;
        } else {
            run(dir, &["init", "--quiet"], t)?;
        }
    }
    if !url.is_empty() {
        match run(dir, &["remote", "get-url", "origin"], t) {
            Err(_) => {
                run(dir, &["remote", "add", "origin", url], t)?;
            }
            Ok(cur) if !same_repo(cur.trim(), url) => {
                return Err(trf("la carpeta ya está ligada a {}; crea otro vault", &[&cur.trim()]));
            }
            Ok(_) => {}
        }
    }
    Ok(cloned)
}

fn head(dir: &Path) -> String {
    run(dir, &["rev-parse", "HEAD"], Duration::from_secs(10))
        .map(|s| s.trim().to_owned())
        .unwrap_or_default()
}

fn has_remote(dir: &Path) -> bool {
    run(dir, &["remote"], Duration::from_secs(10)).is_ok_and(|s| !s.trim().is_empty())
}

/// `git pull --rebase --autostash`; if left half done, aborts so the repo is not broken.
fn pull_flow(dir: &Path) -> Result<bool, String> {
    if !has_remote(dir) {
        return Err(tr("el repositorio no tiene remoto (git remote add origin …)").into());
    }
    let before = head(dir);
    let t = Duration::from_secs(60);
    if let Err(e) = run(dir, &["pull", "--rebase", "--autostash", "--quiet"], t) {
        let low = e.to_lowercase();
        if low.contains("no tracking information")
            || low.contains("no such ref was fetched")
            || low.contains("couldn't find remote ref")
            || low.contains("no se pudo encontrar")
        {
            return Ok(false); // empty remote or new branch without upstream: the push creates it
        }
        let _ = run(dir, &["rebase", "--abort"], Duration::from_secs(10));
        return Err(trf("pull falló (conflicto o sin conexión): {}", &[&e]));
    }
    Ok(before != head(dir))
}

fn commit(dir: &Path) -> Result<(), String> {
    let quick = Duration::from_secs(20);
    run(dir, &["add", "-A"], quick)?;
    let pending = run(dir, &["status", "--porcelain"], quick)?;
    if !pending.trim().is_empty() {
        let msg = format!("auto-sync ({})", std::env::consts::OS);
        run(dir, &["commit", "--quiet", "-m", &msg], quick)
            .map_err(|e| trf("commit falló (¿user.name / user.email?): {}", &[&e]))?;
    }
    Ok(())
}

/// local commit → pull --rebase → push.
fn push_flow(dir: &Path) -> Result<bool, String> {
    commit(dir)?;
    if !has_remote(dir) {
        return Ok(false); // local repository only: committed, done
    }
    let changed = pull_flow(dir)?;
    let t = Duration::from_secs(60);
    if let Err(e) = run(dir, &["push", "--quiet"], t) {
        if e.contains("no upstream") || e.contains("--set-upstream") {
            run(dir, &["push", "--quiet", "-u", "origin", "HEAD"], t)
                .map_err(|e| trf("push falló: {}", &[&e]))?;
        } else {
            return Err(trf("push falló: {}", &[&e]));
        }
    }
    Ok(changed)
}

fn run(dir: &Path, args: &[&str], timeout: Duration) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes -o ConnectTimeout=8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| trf("no se pudo ejecutar git ({}); ¿está instalado y en el PATH?", &[&e]))?;
    fn drain(r: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut r) = r {
                let _ = r.read_to_end(&mut buf);
            }
            String::from_utf8_lossy(&buf).into_owned()
        })
    }
    let (out_thread, err_thread) = (drain(child.stdout.take()), drain(child.stderr.take()));
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let (out, err) = (out_thread.join().unwrap_or_default(), err_thread.join().unwrap_or_default());
                return if status.success() {
                    Ok(out)
                } else {
                    let msg = if err.trim().is_empty() { out } else { err };
                    Err(msg.trim().lines().last().unwrap_or(tr("error desconocido")).to_owned())
                };
            }
            Ok(None) => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(tr("tiempo de espera agotado").into());
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn git(dir: &Path, args: &[&str]) {
        run(dir, args, Duration::from_secs(20)).unwrap();
    }

    #[test]
    fn push_and_pull_between_two_clones() {
        let base = std::env::temp_dir().join(format!("notes-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let bare = base.join("remote.git");
        fs::create_dir_all(&bare).unwrap();
        git(&bare, &["init", "--bare", "--quiet", "-b", "main"]);
        let (a, b) = (base.join("a"), base.join("b"));
        for d in [&a, &b] {
            run(&base, &["clone", "--quiet", &bare.to_string_lossy(), &d.to_string_lossy()], Duration::from_secs(20)).ok();
            fs::create_dir_all(d).unwrap();
            git(d, &["config", "user.email", "t@t"]);
            git(d, &["config", "user.name", "t"]);
            git(d, &["checkout", "-B", "main"]);
        }
        fs::write(a.join("uno.md"), "hola").unwrap();
        let r = push_flow(&a);
        assert!(r.is_ok(), "primer push: {r:?}");
        assert!(pull_flow(&b).unwrap(), "b debe recibir cambios");
        assert_eq!(fs::read_to_string(b.join("uno.md")).unwrap(), "hola");
        // changes on both sides, no conflict
        fs::write(b.join("dos.md"), "desde b").unwrap();
        fs::write(a.join("tres.md"), "desde a").unwrap();
        assert!(push_flow(&b).is_ok());
        assert!(push_flow(&a).is_ok());
        assert!(pull_flow(&b).is_ok());
        assert!(b.join("tres.md").exists() && b.join("dos.md").exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn conflicts_are_found_and_resolved() {
        let base = std::env::temp_dir().join(format!("notes-conf-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let bare = base.join("r.git");
        fs::create_dir_all(&bare).unwrap();
        git(&bare, &["init", "--bare", "--quiet", "-b", "main"]);
        let (a, b) = (base.join("a"), base.join("b"));
        let setup = |d: &Path| {
            git(d, &["config", "user.email", "t@t"]);
            git(d, &["config", "user.name", "t"]);
        };
        git(&base, &["clone", "--quiet", &bare.to_string_lossy(), "a"]);
        setup(&a);
        git(&a, &["checkout", "-B", "main"]);
        fs::write(a.join("Nota ñ.md"), "uno\n").unwrap();
        push_flow(&a).unwrap();
        git(&base, &["clone", "--quiet", &bare.to_string_lossy(), "b"]);
        setup(&b);
        for (choice, expect) in [(Choice::Theirs, "de a 0\n"), (Choice::Mine, "de b 1\n"), (Choice::Both, "de b 2\n\n---\n\nde a 2\n")] {
            let n = match choice { Choice::Theirs => 0, Choice::Mine => 1, Choice::Both => 2 };
            pull_flow(&a).unwrap();
            fs::write(a.join("Nota ñ.md"), format!("de a {n}\n")).unwrap();
            push_flow(&a).unwrap();
            fs::write(b.join("Nota ñ.md"), format!("de b {n}\n")).unwrap();
            assert!(push_flow(&b).is_err());
            let found = find_conflicts(&b).unwrap();
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].path, "Nota ñ.md");
            assert!(!b.join(".git/MERGE_HEAD").exists(), "no debe quedar a medias");
            resolve(&b, &[(found[0].clone(), choice)]).unwrap();
            assert_eq!(fs::read_to_string(b.join("Nota ñ.md")).unwrap(), expect);
            pull_flow(&a).unwrap();
            assert_eq!(fs::read_to_string(a.join("Nota ñ.md")).unwrap(), expect);
        }
        let _ = fs::remove_dir_all(&base);
    }
}
