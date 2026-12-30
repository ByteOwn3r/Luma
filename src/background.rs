//! Sync on close, in a separate process: the window disappears instantly.

use crate::paths;
use crate::sync::{self, Mode};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const FLAG: &str = "--sync";

fn error_file() -> Option<PathBuf> {
    paths::data_dir().map(|d| d.join("sync-error.txt"))
}

pub fn spawn(dir: &Path, mode: &Mode) -> std::io::Result<()> {
    let target = match mode {
        Mode::Off => return Ok(()),
        Mode::Local => "local".to_owned(),
        Mode::Remote(u) => format!("remote:{u}"),
    };
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg(FLAG)
        .arg(dir)
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Its own process group so closing the app does not kill it.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd.spawn().map(|_| ())
}

pub fn run_if_requested() -> bool {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 4 || args[1] != FLAG {
        return false;
    }
    crate::i18n::set(crate::state::State::load().lang.as_deref().unwrap_or("es"));
    let dir = PathBuf::from(&args[2]);
    let target = args[3].to_string_lossy();
    let mode = match target.strip_prefix("remote:") {
        Some(u) => Mode::Remote(u.to_owned()),
        None => Mode::Local,
    };
    let mut result = sync::sync(&dir, &mode, true);
    for _ in 0..2 {
        if result.is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_secs(3));
        result = sync::sync(&dir, &mode, true);
    }
    if let Some(f) = error_file() {
        match result {
            Ok(_) => {
                let _ = std::fs::remove_file(f);
            }
            Err(e) => {
                let _ = std::fs::write(f, format!("{}: {e}", dir.display()));
            }
        }
    }
    true
}

/// Error of the last background push, if any (shown once).
pub fn take_error() -> Option<String> {
    let f = error_file()?;
    let e = std::fs::read_to_string(&f).ok()?;
    let _ = std::fs::remove_file(f);
    Some(e)
}
