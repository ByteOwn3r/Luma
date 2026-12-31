//! Session state (open tabs, window size...). Lives outside the notes repo.

use crate::paths;
use std::path::PathBuf;

// Preferences are stored with the session state. Unknown keys are ignored.
macro_rules! preferences {
    ($($name:ident: $ty:ty = $default:expr),* $(,)?) => {
        #[derive(Clone, PartialEq)]
        pub struct Preferences { $(pub $name: $ty,)* }
        impl Default for Preferences {
            fn default() -> Self { Self { $($name: $default,)* } }
        }
        impl Preferences {
            fn load_field(&mut self, key: &str, value: &str) {
                match key { $(stringify!($name) => { if let Ok(v) = value.parse::<$ty>() { self.$name = v; } },)* _ => {} }
            }
            fn write_fields(&self, out: &mut String) {
                $(out.push_str(&format!("pref.{}={}\n", stringify!($name), self.$name));)*
            }
        }
    };
}

preferences! {
    editor_size: f32 = 16.0,
    reader_size: f32 = 16.0,
    line_spacing: f32 = 1.65,
    column_width: f32 = 740.0,
    monospace: bool = false,
    line_numbers: bool = false,
    autocomplete: bool = true,
    format_bar: bool = false,
    ui_scale: f32 = 1.0,
    compact_tabs: bool = false,
    compact_sidebar: bool = false,
    always_shortcuts: bool = false,
    confirm_close: bool = false,
    confirm_delete: bool = true,
    restore_session: bool = true,
    sort_order: u8 = 0,
}

#[derive(Default, Clone)]
pub struct State {
    pub prefs: Preferences,
    pub pinned: Vec<String>,
    pub open_reader: bool,
    pub hide_counts: bool,
    pub theme: Option<String>,
    pub repo: Option<String>,
    pub vault: Option<String>,
    pub lang: Option<String>,
    /// The first-run screen has been seen.
    pub welcomed: bool,
    /// Default icon and colour (hex) of new notes.
    pub note_icon: Option<String>,
    pub note_color: Option<String>,
    /// Last commands used in the palette.
    pub commands: Vec<String>,
    /// (path relative to the notes folder, open in reading mode)
    pub tabs: Vec<(String, bool)>,
    pub active: usize,
    pub sidebar_open: Option<bool>,
    pub sidebar_w: Option<f32>,
    pub win: Option<(f32, f32)>,
}

fn file() -> Option<PathBuf> {
    paths::data_dir().map(|d| d.join("state.txt"))
}

impl State {
    pub fn load() -> State {
        let mut st = State::default();
        let Some(text) = file().and_then(|f| std::fs::read_to_string(f).ok()) else {
            return st;
        };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            if let Some(key) = k.strip_prefix("pref.") { st.prefs.load_field(key, v); continue; }
            match k {
                "pin" => st.pinned.push(v.to_owned()),
                "open_reader" => st.open_reader = v == "1",
                "hide_counts" => st.hide_counts = v == "1",
                "cmd" => st.commands.push(v.to_owned()),
                "note_icon" => st.note_icon = Some(v.to_owned()),
                "note_color" => st.note_color = Some(v.to_owned()),
                "welcomed" => st.welcomed = v == "1",
                "lang" => st.lang = Some(v.to_owned()),
                "vault" => st.vault = Some(v.to_owned()),
                "theme" => st.theme = Some(v.to_owned()),
                "repo" => st.repo = Some(v.to_owned()),
                "tab" => {
                    if let Some(rel) = v.strip_prefix("r:") {
                        st.tabs.push((rel.to_owned(), true));
                    } else if let Some(rel) = v.strip_prefix("e:") {
                        st.tabs.push((rel.to_owned(), false));
                    }
                }
                "active" => st.active = v.parse().unwrap_or(0),
                "sidebar" => st.sidebar_open = Some(v == "1"),
                "sidebar_w" => st.sidebar_w = v.parse().ok(),
                "win" => {
                    if let Some((w, h)) = v.split_once('x') {
                        if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                            st.win = Some((w, h));
                        }
                    }
                }
                _ => {}
            }
        }
        st
    }

    pub fn save(&self) {
        let Some(f) = file() else { return };
        if let Some(dir) = f.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut out = String::new();
        self.prefs.write_fields(&mut out);
        for p in &self.pinned { out.push_str(&format!("pin={p}\n")); }
        out.push_str(&format!("open_reader={}\nhide_counts={}\n", self.open_reader as u8, self.hide_counts as u8));
        if let Some(t) = &self.theme {
            out.push_str(&format!("theme={t}\n"));
        }
        if let Some(v) = &self.vault {
            out.push_str(&format!("vault={v}\n"));
        }
        for c in &self.commands {
            out.push_str(&format!("cmd={c}\n"));
        }
        if let Some(l) = &self.lang {
            out.push_str(&format!("lang={l}\n"));
        }
        for (key, value) in [("note_icon", &self.note_icon), ("note_color", &self.note_color)] {
            if let Some(v) = value {
                out.push_str(&format!("{key}={v}\n"));
            }
        }
        if self.welcomed {
            out.push_str("welcomed=1\n");
        }
        if let Some(r) = &self.repo {
            out.push_str(&format!("repo={r}\n"));
        }
        for (rel, read) in &self.tabs {
            out.push_str(&format!("tab={}:{}\n", if *read { "r" } else { "e" }, rel));
        }
        out.push_str(&format!("active={}\n", self.active));
        if let Some(o) = self.sidebar_open {
            out.push_str(&format!("sidebar={}\n", if o { 1 } else { 0 }));
        }
        if let Some(w) = self.sidebar_w {
            out.push_str(&format!("sidebar_w={w:.0}\n"));
        }
        if let Some((w, h)) = self.win {
            out.push_str(&format!("win={w:.0}x{h:.0}\n"));
        }
        let _ = std::fs::write(f, out);
    }
}
