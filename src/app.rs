//! Main window: Obsidian-like layout (ribbon, side panel, tabs, editor).

use crate::i18n::{self, tr, trf};
use crate::editing::{self, Edit};
use crate::fuzzy;
use crate::icons::{self, Icon};
use crate::marks::{self, Mark, Marks};
use crate::md_highlight;
use crate::md_render::{self, Action as MdAction};
use crate::paths;
use crate::state::{Preferences, State};
use crate::sync::{Choice, Conflict, GitSync, Status};
use crate::theme::{self, *};
use crate::background;
use crate::vault::{self, Node, NoteRef, Vault};
use crate::vaults::{self, VaultCfg};
use eframe::egui::{
    self,
    text::{CCursor, CCursorRange},
    text_edit::TextEditState,
    pos2, vec2, Align, Align2, Color32, Context, CornerRadius, CursorIcon, Event, FontId, Frame,
    Id, Key, Layout, Margin, Modifiers, Order, Rect, RichText, Sense, Stroke, Ui,
};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

#[path = "extras.rs"]
mod extras;
#[path = "bubble.rs"]
mod bubble;
#[path = "markers.rs"]
mod markers;
#[path = "palette.rs"]
mod palette;
#[path = "welcome.rs"]
mod welcome;
#[path = "settings.rs"]
mod settings;

const RIBBON_W: f32 = 44.0;
const TAB_H: f32 = 36.0;
const ROW_H: f32 = 26.0;
const AUTOSAVE: Duration = Duration::from_millis(900);

fn cmd_key() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl+"
    }
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn open_url(url: &str) {
    if !(url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:")) {
        return;
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(0x0800_0000)
            .spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn ago(d: Duration) -> String {
    let s = d.as_secs();
    if s < 10 {
        tr("ahora mismo").into()
    } else if s < 60 {
        trf("hace {} s", &[&s])
    } else if s < 3600 {
        trf("hace {} min", &[&(s / 60)])
    } else {
        trf("hace {} h", &[&(s / 3600)])
    }
}

// ---------------------------------------------------------------------------------------------
// Configuration and state
// ---------------------------------------------------------------------------------------------

struct Config {
    /// Folder forced by an argument or NOTES_DIR; otherwise one per vault in the data folder.
    vault_override: Option<PathBuf>,
    every: usize,
    idle: Duration,
}

impl Config {
    fn load() -> Config {
        let vault_override = std::env::args()
            .nth(1)
            .filter(|a| !a.starts_with('-'))
            .map(PathBuf::from)
            .or_else(|| paths::env("DIR").map(PathBuf::from));
        let num = |k: &str, d: u64| paths::env(k).and_then(|v| v.to_str()?.parse().ok()).unwrap_or(d);
        Config {
            vault_override,
            every: num("EVERY", 200) as usize,
            idle: Duration::from_secs(num("IDLE_SECS", 30)),
        }
    }
}

/// Opens a notes folder and starts its sync (pull or clone in the background).
fn open_vault(v: &VaultCfg, ctx: &Context) -> (Vault, GitSync) {
    let vault = Vault::open(v.path.clone());
    let git = GitSync::start(v.path.clone(), v.mode(), ctx.clone());
    git.pull();
    (vault, git)
}

/// Vault dialog (new, open folder or edit).
#[derive(Default, Clone)]
struct Form {
    /// Index of the vault being edited; `None` = new one.
    editing: Option<usize>,
    name: String,
    folder: Option<PathBuf>,
    /// Open a folder that already holds Markdown instead of creating one.
    existing: bool,
    git: bool,
    push: bool,
    remote: String,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum SettingsTab {
    Theme,
    Vaults,
    Language,
    Icons,
    Editor,
    #[default]
    General,
}

struct ThemeForm {
    theme: theme::ThemeDef,
    editing: bool,
    previous: String,
}

#[derive(Default)]
struct Settings {
    tab: SettingsTab,
    vault: Option<Form>,
    theme: Option<ThemeForm>,
}

/// `origin` URL of a folder ("" if it has none).
fn origin_of(dir: &Path) -> String {
    std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["remote", "get-url", "origin"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

/// Folder for a new vault: the chosen one if empty; otherwise a subfolder named after it.
fn new_vault_dir(chosen: Option<&Path>, name: &str) -> PathBuf {
    let slug: String = name.chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '-' }).collect();
    let empty = |p: &Path| !p.exists() || std::fs::read_dir(p).is_ok_and(|mut d| d.next().is_none());
    if let Some(d) = chosen {
        if empty(d) {
            return d.to_path_buf();
        }
    }
    let base = chosen.map(Path::to_path_buf).unwrap_or_else(|| paths::data_dir().unwrap_or_default().join("vaults"));
    let mut p = base.join(&slug);
    let mut n = 2;
    while !empty(&p) {
        p = base.join(format!("{slug} {n}"));
        n += 1;
    }
    p
}

fn open_folder(dir: &Path) {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(program).arg(dir).spawn();
}

struct Tab {
    id: u64,
    path: PathBuf,
    text: String,
    read: bool,
    dirty: bool,
    modified: bool,
    last_edit: Instant,
    title: String,
    words: usize,
    chars: usize,
    parsed: Option<(u64, Vec<md_render::Block>)>,
}

impl Tab {
    fn new(id: u64, path: PathBuf, text: String, read: bool) -> Tab {
        let title = stem(&path);
        let mut t = Tab {
            id,
            path,
            text,
            read,
            dirty: false,
            modified: false,
            last_edit: Instant::now(),
            title,
            words: 0,
            chars: 0,
            parsed: None,
        };
        t.recount();
        t
    }

    fn recount(&mut self) {
        self.words = self.text.split_whitespace().count();
        self.chars = self.text.chars().count();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Files,
    Search,
}

enum Act {
    SetPreferences(Preferences),
    FinishClose(bool),
    SetOpenReader(bool),
    SetHideCounts(bool),
    TogglePin(PathBuf),
    Open(PathBuf),
    OpenWiki(String),
    OpenUrl(String),
    NewNote(Option<PathBuf>),
    CloseTab(usize),
    Activate(usize),
    NextTab,
    PrevTab,
    ToggleRead,
    SaveNow,
    ToggleSidebar,
    SetPanel(Panel),
    ToggleFolder(PathBuf),
    CollapseAll,
    OpenSwitcher,
    AskDelete(PathBuf),
    CancelDelete,
    DeleteConfirmed(PathBuf),
    SyncNow,
    Rename(u64, String),
    OpenSettings,
    CloseSettings,
    SetTheme(usize),
    NewTheme,
    EditTheme(usize),
    DeleteTheme(usize),
    SaveTheme,
    CancelTheme,
    NewVault,
    PickFolder(bool),
    CancelVault,
    SwitchVault(usize),
    EditVault(usize),
    RemoveVault(usize),
    SaveVault,
    OpenFolder,
    PickIcon(PathBuf),
    ClosePicker,
    SetMark(Option<PathBuf>, Mark),
    ImportIcons,
    /// Step of the first-run screen; `None` closes it.
    Welcome(Option<usize>),
    DeleteIcon(String),
    SetLanguage(&'static str),
    Find,
    OpenPalette,
    RenameNote,
    SettingsAt(SettingsTab),
    NewFolder(PathBuf),
    RenameFolder(PathBuf),
    NameOk,
    NameCancel,
    Move(PathBuf, PathBuf),
    ShowConflicts,
    HideConflicts,
    Resolve,
}

struct Switcher {
    query: String,
    sel: usize,
    fresh: bool,
}

#[derive(Default)]
struct Search {
    query: String,
    last: String,
    results: Vec<(PathBuf, String, Vec<String>)>,
    focus: bool,
}

pub struct App {
    cfg: Config,
    vault: Vault,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    sidebar_open: bool,
    sidebar_w: f32,
    panel: Panel,
    expanded: HashSet<PathBuf>,
    switcher: Option<Switcher>,
    search: Search,
    git: GitSync,
    typed: usize,
    sync_due: bool,
    unsynced: bool,
    last_activity: Instant,
    recent: Vec<PathBuf>,
    toasts: Vec<(String, Instant)>,
    focus_title: bool,
    select_title: bool,
    focus_editor: bool,
    was_focused: bool,
    last_title: String,
    started: Instant,
    first_frame_logged: bool,
    last_win: Option<(f32, f32)>,
    state_dirty: bool,
    /// `Some(form)` while settings are open.
    settings: Option<Settings>,
    themes: Vec<theme::ThemeDef>,
    prefs: Preferences,
    pending_close: Option<u64>,
    pinned: HashSet<PathBuf>,
    open_reader: bool,
    hide_counts: bool,
    marks: Marks,
    default_mark: Mark,
    icon_cache: std::cell::RefCell<std::collections::HashMap<String, Option<egui::TextureHandle>>>,
    /// Note or folder whose icon is being chosen.
    confirm_delete: Option<PathBuf>,
    picker: Option<PathBuf>,
    welcome: Option<usize>,
    /// Where the bubble points: the tree row of the item, refreshed every frame.
    anchor: std::cell::Cell<Option<egui::Pos2>>,
    find: Option<extras::Find>,
    palette: Option<palette::Palette>,
    recent_commands: Vec<String>,
    complete: Option<extras::Complete>,
    name_dialog: Option<extras::NameDialog>,
    conflicts: Option<Vec<(Conflict, Choice)>>,
    vaults: Vec<VaultCfg>,
    current: VaultCfg,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, started: Instant) -> App {
        let state = State::load();
        i18n::set(state.lang.as_deref().unwrap_or("es"));
        let themes = theme::load_all();
        let chosen = themes.iter().find(|t| Some(&t.id) == state.theme.as_ref()).unwrap_or(&themes[0]);
        theme::apply(&cc.egui_ctx, chosen);
        let cfg = Config::load();
        let vaults = vaults::load(state.repo.as_deref());
        let current = match &cfg.vault_override {
            Some(d) => VaultCfg {
                name: d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Notas".into()),
                path: d.clone(),
                git: d.join(".git").exists(),
                push: true,
                remote: String::new(),
            },
            None => vaults
                .iter()
                .find(|v| Some(&v.name) == state.vault.as_ref())
                .unwrap_or(&vaults[0])
                .clone(),
        };
        let (vault, git) = open_vault(&current, &cc.egui_ctx);
        let mut app = App {
            cfg,
            vault,
            tabs: vec![],
            active: 0,
            next_id: 1,
            sidebar_open: state.sidebar_open.unwrap_or(true),
            sidebar_w: state.sidebar_w.unwrap_or(272.0),
            panel: Panel::Files,
            expanded: HashSet::new(),
            switcher: None,
            search: Search::default(),
            git,
            typed: 0,
            sync_due: false,
            unsynced: false,
            last_activity: Instant::now(),
            recent: vec![],
            toasts: vec![],
            focus_title: false,
            select_title: false,
            focus_editor: false,
            was_focused: true,
            last_title: String::new(),
            started,
            first_frame_logged: false,
            last_win: None,
            state_dirty: false,
            settings: None,
            themes,
            prefs: state.prefs.clone(),
            pending_close: None,
            pinned: state.pinned.iter().map(PathBuf::from).collect(),
            open_reader: state.open_reader,
            hide_counts: state.hide_counts,
            marks: Marks::default(),
            default_mark: Mark {
                icon: state.note_icon.clone().unwrap_or_default(),
                color: state.note_color.as_deref().and_then(marks::color_from_hex),
            },
            icon_cache: Default::default(),
            confirm_delete: None,
            picker: None,
            welcome: (!state.welcomed).then_some(0),
            anchor: Default::default(),
            find: None,
            palette: None,
            recent_commands: state.commands.clone(),
            complete: None,
            name_dialog: None,
            conflicts: None,
            vaults,
            current,
        };
        app.reload_marks();
        for (rel, read) in state.tabs.iter().filter(|_| state.prefs.restore_session) {
            let p = app.vault.root.join(rel);
            if p.is_file() {
                app.open_path(&p);
                if let Some(t) = app.tabs.last_mut() {
                    t.read = *read;
                }
            }
        }
        app.active = state.active.min(app.tabs.len().saturating_sub(1));
        app.state_dirty = false;
        vaults::save(&app.vaults);
        if let Some(e) = background::take_error() {
            app.toast(trf("La última subida en segundo plano falló: {}", &[&e]));
        }
        app
    }

    // -----------------------------------------------------------------------------------------
    // Logic
    // -----------------------------------------------------------------------------------------

    fn toast(&mut self, msg: impl Into<String>) {
        self.toasts.push((msg.into(), Instant::now()));
    }

    fn touch_recent(&mut self, p: &Path) {
        self.recent.retain(|r| r != p);
        self.recent.insert(0, p.to_path_buf());
        self.recent.truncate(20);
    }

    fn expand_to(&mut self, p: &Path) {
        let mut cur = p.parent();
        while let Some(d) = cur {
            if d == self.vault.root || !d.starts_with(&self.vault.root) {
                break;
            }
            self.expanded.insert(d.to_path_buf());
            cur = d.parent();
        }
    }

    fn open_path(&mut self, path: &Path) {
        if let Some(i) = self.tabs.iter().position(|t| t.path == path) {
            self.active = i;
            self.touch_recent(path);
            return;
        }
        match vault::read_note(path) {
            Ok(text) => {
                let id = self.next_id;
                self.next_id += 1;
                self.tabs.push(Tab::new(id, path.to_path_buf(), text, self.open_reader));
                self.active = self.tabs.len() - 1;
                self.expand_to(path);
                self.touch_recent(path);
                self.state_dirty = true;
            }
            Err(e) => self.toast(trf("No se pudo abrir la nota: {}", &[&e])),
        }
    }

    fn save_tab_at(&mut self, i: usize) {
        let Some(t) = self.tabs.get_mut(i) else { return };
        if !t.dirty {
            return;
        }
        match vault::write_note(&t.path, &t.text) {
            Ok(()) => {
                t.dirty = false;
                self.unsynced = true;
            }
            Err(e) => {
                let msg = trf("No se pudo guardar «{}»: {}", &[&t.title, &e]);
                self.toast(msg);
            }
        }
    }

    fn save_all(&mut self) {
        for i in 0..self.tabs.len() {
            self.save_tab_at(i);
        }
    }

    fn push_now(&mut self) {
        self.save_all();
        if self.current.git {
            self.git.push();
        }
        self.unsynced = false;
        self.sync_due = false;
        self.typed = 0;
    }

    fn close_tab(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        self.save_tab_at(i);
        self.tabs.remove(i);
        if self.tabs.is_empty() {
            self.active = 0;
        } else if i < self.active || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1).min(self.tabs.len() - 1);
        }
        self.state_dirty = true;
    }

    fn new_note(&mut self, dir: Option<PathBuf>) {
        let dir = dir.unwrap_or_else(|| self.vault.root.clone());
        let path = self.vault.new_note_path(&dir);
        if let Err(e) = std::fs::write(&path, "") {
            self.toast(trf("No se pudo crear la nota: {}", &[&e]));
            return;
        }
        self.vault.rescan();
        self.mark_new_note(&path);
        self.open_path(&path);
        self.focus_title = true;
        self.select_title = true;
    }

    fn reload_clean_tabs(&mut self) {
        let mut gone = vec![];
        for t in self.tabs.iter_mut() {
            if t.dirty {
                continue;
            }
            match vault::read_note(&t.path) {
                Ok(s) => {
                    if s != t.text {
                        t.text = s;
                        t.parsed = None;
                        t.recount();
                    }
                }
                Err(_) => gone.push(t.id),
            }
        }
        for id in gone {
            if let Some(i) = self.tabs.iter().position(|t| t.id == id) {
                self.tabs.remove(i);
                self.active = self.active.min(self.tabs.len().saturating_sub(1));
                self.toast(tr("Una nota abierta ha desaparecido del disco y se ha cerrado"));
            }
        }
    }

    fn run_search(&mut self) {
        let q = self.search.query.trim().to_lowercase();
        self.search.results.clear();
        if q.chars().count() < 2 {
            return;
        }
        for n in &self.vault.notes {
            let name_hit = n.name.to_lowercase().contains(&q);
            let Ok(content) = std::fs::read_to_string(&n.path) else { continue };
            let mut snippets = vec![];
            for line in content.lines() {
                let lower = line.to_lowercase();
                if let Some(b) = lower.find(&q) {
                    let chars: Vec<char> = line.chars().collect();
                    let pos = lower[..b].chars().count().min(chars.len());
                    let start = pos.saturating_sub(26);
                    let end = (pos + 70).min(chars.len());
                    let mut snip: String = chars[start..end].iter().collect::<String>().trim().to_owned();
                    if start > 0 {
                        snip = format!("…{snip}");
                    }
                    if end < chars.len() {
                        snip.push('…');
                    }
                    snippets.push(snip);
                    if snippets.len() >= 3 {
                        break;
                    }
                }
            }
            if name_hit || !snippets.is_empty() {
                self.search.results.push((n.path.clone(), n.rel.clone(), snippets));
                if self.search.results.len() >= 100 {
                    break;
                }
            }
        }
    }

    fn persist_state(&mut self) {
        let st = State {
            prefs: self.prefs.clone(),
            pinned: self.pinned.iter().map(|p| p.to_string_lossy().into_owned()).collect(),
            open_reader: self.open_reader,
            hide_counts: self.hide_counts,
            theme: Some(theme::current_id()),
            repo: None,
            vault: Some(self.current.name.clone()),
            commands: self.recent_commands.clone(),
            welcomed: self.welcome.is_none(),
            note_icon: (!self.default_mark.icon.is_empty()).then(|| self.default_mark.icon.clone()),
            note_color: self.default_mark.color.map(marks::color_to_hex),
            lang: Some(i18n::current().to_owned()),
            tabs: self.tabs.iter().map(|t| (self.vault.rel_path(&t.path), t.read)).collect(),
            active: self.active,
            sidebar_open: Some(self.sidebar_open),
            sidebar_w: Some(self.sidebar_w),
            win: self.last_win,
        };
        st.save();
        self.state_dirty = false;
    }

    fn shortcuts(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let active = self.active;
        if let Some(p) = &mut self.palette {
            p.read_keys(ctx);
        }
        ctx.input_mut(|i| {
            for (index, key) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9].into_iter().enumerate() {
                if i.consume_key(cmd, key) { acts.push(Act::Activate(index)); }
            }
            if i.consume_key(cmd, Key::P) {
                acts.push(Act::OpenPalette);
            }
            if i.consume_key(cmd_shift, Key::F) {
                acts.push(Act::SetPanel(Panel::Search));
            }
            if i.consume_key(cmd, Key::Comma) {
                acts.push(Act::OpenSettings);
            }
            if i.consume_key(cmd, Key::F) {
                acts.push(Act::Find);
            }
            if i.consume_key(cmd, Key::O) {
                acts.push(Act::OpenSwitcher);
            }
            if i.consume_key(cmd, Key::N) {
                acts.push(Act::NewNote(None));
            }
            if i.consume_key(cmd, Key::W) {
                acts.push(Act::CloseTab(active));
            }
            if i.consume_key(cmd, Key::E) {
                acts.push(Act::ToggleRead);
            }
            if i.consume_key(cmd, Key::S) {
                acts.push(Act::SaveNow);
            }
            if i.consume_key(cmd, Key::Backslash) {
                acts.push(Act::ToggleSidebar);
            }
            if i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::Tab) {
                acts.push(Act::PrevTab);
            } else if i.consume_key(Modifiers::CTRL, Key::Tab) {
                acts.push(Act::NextTab);
            }
        });
    }

    fn switch_vault(&mut self, ctx: &Context, v: VaultCfg) {
        // Whatever is pending in the previous vault is pushed by its own process.
        self.save_all();
        let _ = background::spawn(&self.current.path, &self.current.mode());
        self.tabs.clear();
        self.active = 0;
        self.expanded.clear();
        self.recent.clear();
        self.search = Search::default();
        self.find = None;
        self.complete = None;
        self.name_dialog = None;
        self.conflicts = None;
        self.typed = 0;
        self.unsynced = false;
        self.sync_due = false;
        let (vault, git) = open_vault(&v, ctx);
        self.vault = vault;
        self.git = git;
        self.picker = None;
        self.reload_marks();
        self.current = v;
        self.state_dirty = true;
        self.settings = None;
    }

    fn pick_folder(&mut self, existing: bool) {
        let title = if existing { tr("Elige la carpeta con tus notas") } else { tr("Elige dónde guardar el vault") };
        let Some(dir) = rfd::FileDialog::new().set_title(title).pick_folder() else { return };
        let Some(form) = self.settings.as_mut().and_then(|s| s.vault.as_mut()) else { return };
        form.existing = existing;
        if existing {
            if form.name.trim().is_empty() {
                form.name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            }
            form.git = dir.join(".git").exists();
            form.remote = origin_of(&dir);
            form.push = !form.remote.is_empty();
        }
        form.folder = Some(dir);
    }

    fn save_vault(&mut self, ctx: &Context) {
        let Some(f) = self.settings.as_ref().and_then(|s| s.vault.clone()) else { return };
        let name = f.name.trim().replace(['\t', '\n'], " ");
        if name.is_empty() || self.vaults.iter().enumerate().any(|(i, v)| v.name == name && Some(i) != f.editing) {
            self.toast(tr("Pon un nombre que no esté repetido"));
            return;
        }
        let mut remote = String::new();
        if f.git && f.push {
            let has_origin = f.folder.as_ref().is_some_and(|d| !origin_of(d).is_empty());
            match paths::normalize_repo(&f.remote) {
                Some(u) => remote = u,
                // empty = use the origin the folder already has
                None if f.remote.trim().is_empty() && has_origin => {}
                None if has_origin && f.remote.trim() == f.folder.as_deref().map(origin_of).unwrap_or_default() => {}
                None => {
                    self.toast(tr("Repo no válido: usa usuario/repo o una URL https o ssh"));
                    return;
                }
            }
        }
        let path = match (f.editing, &f.folder) {
            (Some(i), _) => self.vaults[i].path.clone(),
            (None, Some(dir)) if f.existing => dir.clone(),
            (None, None) if f.existing => {
                self.toast(tr("Elige la carpeta que quieres abrir"));
                return;
            }
            (None, chosen) => new_vault_dir(chosen.as_deref(), &name),
        };
        if self.vaults.iter().enumerate().any(|(i, v)| v.path == path && Some(i) != f.editing) {
            self.toast(tr("Esa carpeta ya es de otro vault"));
            return;
        }
        if let Err(e) = std::fs::create_dir_all(&path) {
            self.toast(trf("No se pudo crear la carpeta: {}", &[&e]));
            return;
        }
        let v = VaultCfg { name, path, git: f.git, push: f.git && f.push, remote };
        let was_current = f.editing.is_some_and(|i| self.vaults[i].path == self.current.path);
        match f.editing {
            Some(i) => self.vaults[i] = v.clone(),
            None => self.vaults.push(v.clone()),
        }
        vaults::save(&self.vaults);
        if f.editing.is_none() || was_current {
            self.switch_vault(ctx, v);
        } else if let Some(s) = &mut self.settings {
            s.vault = None;
        }
    }

    fn open_theme_form(&mut self, index: Option<usize>) {
        let previous = theme::current_id();
        let (theme, editing) = match index.and_then(|i| self.themes.get(i)) {
            Some(t) => (t.clone(), true),
            None => {
                let mut t = self.themes.iter().find(|t| t.id == previous).unwrap_or(&self.themes[0]).clone();
                let n = (1..).find(|n| !self.themes.iter().any(|x| x.id == format!("custom-{n}"))).unwrap_or(1);
                t.id = format!("custom-{n}");
                t.name = trf("Mi tema {}", &[&n]);
                t.custom = true;
                (t, false)
            }
        };
        if let Some(s) = &mut self.settings {
            s.theme = Some(ThemeForm { theme, editing, previous });
        }
    }

    fn close_theme_form(&mut self, ctx: &Context, save: bool) {
        let Some(mut f) = self.settings.as_mut().and_then(|s| s.theme.take()) else { return };
        if save {
            f.theme.name = f.theme.name.trim().replace(['\t', '\n'], " ");
            if f.theme.name.is_empty() {
                f.theme.name = f.theme.id.clone();
            }
            match self.themes.iter_mut().find(|t| t.id == f.theme.id) {
                Some(t) => *t = f.theme.clone(),
                None => self.themes.push(f.theme.clone()),
            }
            theme::save_custom(&self.themes);
            theme::set_theme(ctx, &f.theme);
            self.state_dirty = true;
        } else if let Some(t) = self.themes.iter().find(|t| t.id == f.previous) {
            theme::set_theme(ctx, t);
        }
    }

    fn apply(&mut self, ctx: &Context, act: Act) {
        match act {
            Act::SetLanguage(code) => {
                i18n::set(code);
                // the palette remembers commands by their label
                self.recent_commands.clear();
                self.state_dirty = true;
            }
            Act::OpenSettings => {
                if self.settings.is_none() {
                    self.settings = Some(Settings::default());
                } else {
                    let id = settings::settings_id();
                    ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Focus);
                }
            }
            Act::CloseSettings => {
                self.close_theme_form(ctx, false);
                self.settings = None;
            }
            Act::SetTheme(i) => {
                if let Some(t) = self.themes.get(i) {
                    theme::set_theme(ctx, t);
                    self.state_dirty = true;
                }
            }
            Act::NewTheme => self.open_theme_form(None),
            Act::EditTheme(i) => self.open_theme_form(Some(i)),
            Act::SaveTheme => self.close_theme_form(ctx, true),
            Act::CancelTheme => self.close_theme_form(ctx, false),
            Act::DeleteTheme(i) => {
                if self.themes.get(i).is_some_and(|t| t.custom) {
                    let gone = self.themes.remove(i);
                    theme::save_custom(&self.themes);
                    if gone.id == theme::current_id() {
                        theme::set_theme(ctx, &self.themes[0]);
                        self.state_dirty = true;
                    }
                }
            }
            Act::NewVault => {
                if let Some(s) = &mut self.settings {
                    s.vault = Some(Form { git: true, ..Form::default() });
                }
            }
            Act::PickFolder(existing) => self.pick_folder(existing),
            Act::CancelVault => {
                if let Some(s) = &mut self.settings {
                    s.vault = None;
                }
            }
            Act::SwitchVault(i) => {
                if let Some(v) = self.vaults.get(i).cloned() {
                    if v.path != self.current.path {
                        self.switch_vault(ctx, v);
                    }
                }
            }
            Act::EditVault(i) => {
                if let (Some(v), Some(s)) = (self.vaults.get(i), &mut self.settings) {
                    s.vault = Some(Form {
                        editing: Some(i),
                        name: v.name.clone(),
                        folder: Some(v.path.clone()),
                        existing: true,
                        git: v.git,
                        push: v.push,
                        remote: v.remote.clone(),
                    });
                }
            }
            Act::RemoveVault(i) => {
                if self.vaults.len() > 1 && self.vaults.get(i).is_some_and(|v| v.path != self.current.path) {
                    self.vaults.remove(i);
                    vaults::save(&self.vaults);
                }
            }
            Act::SaveVault => self.save_vault(ctx),
            Act::OpenFolder => open_folder(&self.vault.root),
            Act::PickIcon(path) => self.picker = Some(path),
            Act::ClosePicker => self.picker = None,
            Act::SetMark(target, mark) => self.set_mark(target, mark),
            Act::Welcome(step) => {
                self.welcome = step;
                self.state_dirty = true;
            }
            Act::ImportIcons => {
                let Some(files) = rfd::FileDialog::new().add_filter("SVG", &["svg"]).pick_files() else { return };
                let bad: Vec<String> = files
                    .iter()
                    .filter(|f| self.marks.import(f).is_none())
                    .filter_map(|f| f.file_name().map(|n| n.to_string_lossy().into_owned()))
                    .collect();
                if !bad.is_empty() {
                    self.toast(trf("No es un SVG válido: {}", &[&bad.join(", ")]));
                }
                if bad.len() < files.len() {
                    self.toast(trf("Iconos importados: {}", &[&(files.len() - bad.len())]));
                    self.unsynced = true;
                    self.last_activity = Instant::now();
                }
            }
            Act::DeleteIcon(name) => match self.marks.delete_icon(&name) {
                Ok(()) => {
                    self.icon_cache.borrow_mut().remove(&name);
                    if self.default_mark.icon == name {
                        self.default_mark.icon.clear();
                        self.state_dirty = true;
                    }
                    self.unsynced = true;
                    self.last_activity = Instant::now();
                }
                Err(e) => self.toast(trf("No se pudo eliminar: {}", &[&e])),
            },
            Act::Find => self.open_find(),
            Act::OpenPalette => {
                self.switcher = None;
                self.complete = None;
                self.palette = if self.palette.is_some() { None } else { Some(palette::Palette::new()) };
            }
            Act::RenameNote => {
                if !self.tabs.is_empty() {
                    self.focus_title = true;
                    self.select_title = true;
                }
            }
            Act::SettingsAt(tab) => {
                self.apply(ctx, Act::OpenSettings);
                if let Some(s) = &mut self.settings {
                    s.tab = tab;
                }
            }
            Act::NewFolder(dir) => self.name_dialog = Some(extras::NameDialog::new(dir, false)),
            Act::RenameFolder(dir) => self.name_dialog = Some(extras::NameDialog::new(dir, true)),
            Act::NameCancel => self.name_dialog = None,
            Act::NameOk => self.apply_name(),
            Act::Move(from, to) => self.move_into(&from, &to),
            Act::ShowConflicts => self.show_conflicts(),
            Act::HideConflicts => self.conflicts = None,
            Act::Resolve => {
                if let Some(c) = self.conflicts.take() {
                    self.save_all();
                    self.git.resolve(c);
                }
            }
            Act::Open(p) => self.open_path(&p),
            Act::OpenWiki(link) => {
                if let Some(n) = self.vault.resolve(&link) {
                    let p = n.path.clone();
                    self.open_path(&p);
                } else {
                    let name = link.split('|').next().unwrap_or("").split('#').next().unwrap_or("");
                    match vault::sanitize_name(name) {
                        Some(clean) => {
                            let p = self.vault.root.join(format!("{clean}.md"));
                            if std::fs::write(&p, "").is_ok() {
                                self.vault.rescan();
                                self.mark_new_note(&p);
                                self.open_path(&p);
                                self.focus_editor = true;
                            }
                        }
                        None => self.toast(tr("Enlace de nota no válido")),
                    }
                }
            }
            Act::SetPreferences(p) => { self.prefs = p; self.state_dirty = true; }
            Act::FinishClose(yes) => {
                if let Some(id) = self.pending_close.take() {
                    if yes { if let Some(i) = self.tabs.iter().position(|t| t.id == id) { self.close_tab(i); } }
                }
            }
            Act::SetOpenReader(v) => { self.open_reader = v; self.state_dirty = true; }
            Act::SetHideCounts(v) => { self.hide_counts = v; self.state_dirty = true; }
            Act::TogglePin(p) => {
                if !self.pinned.remove(&p) { self.pinned.insert(p); }
                self.state_dirty = true;
            }
            Act::OpenUrl(u) => open_url(&u),
            Act::NewNote(dir) => self.new_note(dir),
            Act::CloseTab(i) => {
                if self.prefs.confirm_close && self.tabs.get(i).is_some_and(|t| t.modified) {
                    self.pending_close = self.tabs.get(i).map(|t| t.id);
                } else { self.close_tab(i); }
            }
            Act::Activate(i) => {
                if i < self.tabs.len() {
                    self.active = i;
                    self.state_dirty = true;
                }
            }
            Act::NextTab => {
                if !self.tabs.is_empty() {
                    self.active = (self.active + 1) % self.tabs.len();
                    self.state_dirty = true;
                }
            }
            Act::PrevTab => {
                if !self.tabs.is_empty() {
                    self.active = (self.active + self.tabs.len() - 1) % self.tabs.len();
                    self.state_dirty = true;
                }
            }
            Act::ToggleRead => {
                if let Some(t) = self.tabs.get_mut(self.active) {
                    t.read = !t.read;
                    if !t.read {
                        self.focus_editor = true;
                    }
                    self.state_dirty = true;
                }
            }
            Act::SaveNow => self.save_all(),
            Act::ToggleSidebar => {
                self.sidebar_open = !self.sidebar_open;
                self.state_dirty = true;
            }
            Act::SetPanel(p) => {
                self.panel = p;
                self.sidebar_open = true;
                if p == Panel::Search {
                    self.search.focus = true;
                }
            }
            Act::ToggleFolder(p) => {
                if !self.expanded.remove(&p) {
                    self.expanded.insert(p);
                }
            }
            Act::CollapseAll => self.expanded.clear(),
            Act::OpenSwitcher => self.switcher = Some(Switcher { query: String::new(), sel: 0, fresh: true }),
            Act::AskDelete(p) => {
                if self.prefs.confirm_delete { self.confirm_delete = Some(p); }
                else { self.apply(ctx, Act::DeleteConfirmed(p)); }
            }
            Act::CancelDelete => self.confirm_delete = None,
            Act::DeleteConfirmed(p) => {
                self.confirm_delete = None;
                self.tabs.retain(|t| !t.path.starts_with(&p));
                self.active = self.active.min(self.tabs.len().saturating_sub(1));
                if p == self.vault.root || !p.starts_with(&self.vault.root) {
                    return;
                }
                let removed = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
                match removed {
                    Ok(()) => {
                        self.pinned.retain(|x| !x.starts_with(&p));
                        self.marks.remove(&self.vault.rel_path(&p));
                        self.vault.rescan();
                        self.unsynced = true;
                    }
                    Err(e) => self.toast(trf("No se pudo eliminar: {}", &[&e])),
                }
                self.state_dirty = true;
            }
            Act::SyncNow => self.push_now(),
            Act::Rename(id, name) => self.rename(id, &name),
        }
    }

    fn move_pins(&mut self, old: &Path, new: &Path) {
        let moved: Vec<_> = self.pinned.iter().filter(|p| p.starts_with(old)).cloned().collect();
        for p in moved {
            self.pinned.remove(&p);
            if let Ok(suffix) = p.strip_prefix(old) { self.pinned.insert(new.join(suffix)); }
        }
        self.state_dirty = true;
    }

    fn rename(&mut self, id: u64, name: &str) {
        let Some(i) = self.tabs.iter().position(|t| t.id == id) else { return };
        let old = self.tabs[i].path.clone();
        let cur = stem(&old);
        let Some(clean) = vault::sanitize_name(name) else {
            self.tabs[i].title = cur;
            self.toast(format!("{}: / \\ : * ? \" < > |", tr("Nombre no válido")));
            return;
        };
        if clean == cur {
            self.tabs[i].title = cur;
            return;
        }
        let new = old.with_file_name(format!("{clean}.md"));
        if new.exists() && clean.to_lowercase() != cur.to_lowercase() {
            self.tabs[i].title = cur;
            self.toast(tr("Ya existe una nota con ese nombre"));
            return;
        }
        self.save_tab_at(i);
        match std::fs::rename(&old, &new) {
            Ok(()) => {
                self.move_pins(&old, &new);
                self.marks.rename(&self.vault.rel_path(&old), &self.vault.rel_path(&new));
                self.tabs[i].path = new.clone();
                self.tabs[i].title = clean;
                for r in self.recent.iter_mut() {
                    if *r == old {
                        *r = new.clone();
                    }
                }
                self.vault.rescan();
                self.unsynced = true;
                self.state_dirty = true;
            }
            Err(e) => {
                self.tabs[i].title = cur;
                self.toast(trf("No se pudo renombrar: {}", &[&e]));
            }
        }
    }

    /// Autosave, sync triggers and repaint scheduling.
    fn tick(&mut self, ctx: &Context) {
        let now = Instant::now();
        let mut next: Option<Duration> = None;
        let mut want = |d: Duration| next = Some(next.map_or(d, |n: Duration| n.min(d)));

        // debounced autosave
        let mut to_save = vec![];
        for (i, t) in self.tabs.iter().enumerate() {
            if t.dirty {
                let el = now.duration_since(t.last_edit);
                if el >= AUTOSAVE {
                    to_save.push(i);
                } else {
                    want(AUTOSAVE - el);
                }
            }
        }
        for i in to_save {
            self.save_tab_at(i);
        }

        // typed characters threshold → sync as soon as everything is saved
        if self.typed >= self.cfg.every {
            self.sync_due = true;
            self.typed = 0;
        }
        let any_dirty = self.tabs.iter().any(|t| t.dirty);
        if self.sync_due && !any_dirty {
            self.push_now();
        }

        // safety net: unpushed changes and you have been idle for a while, so push
        if self.unsynced && !any_dirty && self.current.git {
            let idle = now.duration_since(self.last_activity);
            if idle >= self.cfg.idle {
                self.push_now();
            } else {
                want(self.cfg.idle - idle);
            }
        }

        // toasts
        self.toasts.retain(|(_, t)| now.duration_since(*t) < Duration::from_secs(5));
        for (_, t) in &self.toasts {
            want(Duration::from_secs(5).saturating_sub(now.duration_since(*t)) + Duration::from_millis(30));
        }

        // "X min ago" label of the sync status
        if matches!(self.git.status(), Status::Ok(_)) {
            want(Duration::from_secs(20));
        }
        if let Some(d) = next {
            ctx.request_repaint_after(d);
        }

        // window title
        let title = match self.tabs.get(self.active) {
            Some(t) => format!("{} — Luma", stem(&t.path)),
            None => "Luma".to_owned(),
        };
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
        if let Some(r) = ctx.input(|i| i.viewport().inner_rect) {
            let w = (r.width(), r.height());
            if self.last_win != Some(w) {
                self.last_win = Some(w);
            }
        }
        if self.state_dirty {
            self.persist_state();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let zoom = self.prefs.ui_scale.clamp(0.8, 1.5);
        if (ctx.zoom_factor() - zoom).abs() > 0.001 { ctx.set_zoom_factor(zoom); }
        if !self.first_frame_logged {
            self.first_frame_logged = true;
            if paths::env("TIMING").is_some() {
                eprintln!("[notes] first frame after {:?}", self.started.elapsed());
            }
        }
        let mut acts: Vec<Act> = Vec::new();
        if self.welcome.is_none() {
            self.shortcuts(ctx, &mut acts);
        }

        // changes brought in by git
        if self.git.shared.remote_changed.swap(false, Ordering::SeqCst) {
            self.vault.rescan();
            self.reload_clean_tabs();
            self.reload_marks();
        }

        if self.git.shared.conflicts_found.swap(false, Ordering::SeqCst) {
            self.show_conflicts();
        }

        // window focus: reload when coming back; save and push when leaving
        let focused = ctx.input(|i| i.focused);
        if focused && !self.was_focused {
            self.vault.rescan();
            self.reload_clean_tabs();
            self.reload_marks();
            self.git.pull();
        } else if !focused && self.was_focused {
            self.save_all();
            if self.unsynced {
                self.push_now();
            }
        }
        self.was_focused = focused;

        self.ui_status(ctx, &mut acts);
        if self.welcome.is_some() {
            self.ui_welcome(ctx, &mut acts);
            self.ui_settings(ctx, &mut acts);
            self.draw_toasts(ctx, 12.0);
        } else {
            self.anchor.set(None);
            self.ui_ribbon(ctx, &mut acts);
            let sidebar_progress = ctx.animate_bool_with_time(Id::new("sidebar_slide"), self.sidebar_open, 0.22);
            if sidebar_progress > 0.001 {
                self.ui_sidebar(ctx, &mut acts, sidebar_progress);
            }
            self.ui_tabs(ctx, &mut acts);
            egui::CentralPanel::default()
                .frame(Frame::new().fill(bg0()))
                .show(ctx, |ui| {
                    if self.tabs.is_empty() {
                        self.ui_empty(ui, &mut acts);
                    } else {
                        self.ui_note(ui, ctx, &mut acts);
                    }
                });
            self.ui_overlays(ctx, &mut acts);

        }
        for a in acts {
            self.apply(ctx, a);
        }
        self.tick(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_all();
        self.persist_state();
        if let Err(e) = background::spawn(&self.current.path, &self.current.mode()) {
            eprintln!("[notes] could not start the background push: {e}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Interface
// ---------------------------------------------------------------------------------------------

fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let hovered = resp.hovered();
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), hovered, 0.14);
    let selected = ui.ctx().animate_bool_with_time(resp.id.with("active"), active, 0.16);
    let fill = settings::mix_tab_color(settings::mix_tab_color(bg0_h(), bg1(), hover), bg2(), selected);
    ui.painter().rect_filled(rect, 6.0, fill);
    let color = settings::mix_tab_color(fg4(), fg0(), hover.max(selected));
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(17.0, 17.0)), icon, color);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(tip)
}

fn link(ui: &mut Ui, text: &str) -> bool {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(15.0), blue());
    let size = galley.size() + vec2(0.0, 10.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let pos = pos2(rect.left(), rect.top() + 5.0);
    let line_y = pos.y + galley.size().y;
    ui.painter().galley(pos, galley, blue());
    if hovered {
        ui.painter()
            .line_segment([pos2(rect.left(), line_y), pos2(rect.right(), line_y)], Stroke::new(1.0, blue()));
    }
    resp.clicked()
}

fn sync_label(status: &Status) -> (String, Color32, bool, String) {
    match status {
        Status::NoRepo => (
            tr("Sin git").into(),
            gray(),
            false,
            tr("Este vault no usa git").into(),
        ),
        Status::Idle => (tr("Sin sincronizar").into(), fg4(), false, tr("Clic para sincronizar ahora").into()),
        Status::Working(m) => ((*m).to_owned(), yellow(), true, tr("Hablando con git…").into()),
        Status::Ok(t) => (
            trf("Sincronizado {}", &[&ago(t.elapsed())]),
            aqua(),
            false,
            tr("Clic para sincronizar ahora").into(),
        ),
        Status::Conflict(n) => (
            trf("Conflicto en {} nota(s): resolver", &[&n]),
            orange(),
            false,
            tr("Se ha cambiado en dos sitios. Clic para elegir").into(),
        ),
        Status::Error(e) => (
            tr("Error de sincronización").into(),
            red(),
            false,
            format!("{e}\n\n{}", tr("Clic para reintentar")),
        ),
    }
}

/// Obsidian-like editing shortcuts. Returns true if it changed the text.
fn editor_keys(ctx: &Context, id: Id, text: &mut String, autocomplete: bool) -> bool {
    // If there is IME composition this frame (dead keys, CJK...), leave everything alone.
    if ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Ime(_)))) {
        return false;
    }
    let Some(mut st) = TextEditState::load(ctx, id) else { return false };
    let Some(range) = st.cursor.char_range() else { return false };
    let [a, b] = range.sorted_cursors();
    let (a, b) = (a.index, b.index);
    let mut edit: Option<Edit> = None;
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND, Key::B) {
            edit = Some(editing::wrap_selection(text, a, b, "**"));
        } else if i.consume_key(Modifiers::COMMAND, Key::I) {
            edit = Some(editing::wrap_selection(text, a, b, "*"));
        } else if autocomplete && !i.modifiers.shift
            && !i.modifiers.command
            && !i.modifiers.alt
            && i.consume_key(Modifiers::NONE, Key::Enter)
        {
            edit = Some(editing::on_enter(text, a, b));
        } else if i.modifiers.shift && !i.modifiers.command && i.consume_key(Modifiers::SHIFT, Key::Tab) {
            edit = editing::on_tab(text, a, b, true);
        } else if !i.modifiers.shift && !i.modifiers.command && i.consume_key(Modifiers::NONE, Key::Tab) {
            edit = editing::on_tab(text, a, b, false)
                .or_else(|| Some(Edit { from: a, to: b, with: "\t".into(), sel: (a + 1, a + 1) }));
        }
    });
    let Some(e) = edit else { return false };
    editing::apply(text, &e);
    st.cursor
        .set_char_range(Some(CCursorRange::two(CCursor::new(e.sel.0), CCursor::new(e.sel.1))));
    st.store(ctx, id);
    true
}

impl App {
    // ---- status bar ------------------------------------------------------------------

    fn ui_status(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let status = self.git.status();
        let counts = if self.hide_counts { None } else { self
            .tabs
            .get(self.active)
            .map(|t| trf("{} palabras   {} caracteres", &[&t.words, &t.chars])) };
        egui::TopBottomPanel::bottom("status")
            .exact_height(26.0)
            .frame(Frame::new().fill(bg0_h()).inner_margin(Margin::symmetric(12, 0)))
            .show(ctx, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some(c) = &counts {
                        ui.label(RichText::new(c).size(12.0).color(fg4()));
                        ui.add_space(16.0);
                    }
                    let (mut text, color, spin, tip) = sync_label(&status);
                    if !self.current.push && matches!(status, Status::Ok(_)) {
                        text = tr("Git local al día").into();
                    }
                    let galley = ui.painter().layout_no_wrap(text, FontId::proportional(12.0), color);
                    let (rect, resp) = ui.allocate_exact_size(vec2(24.0 + galley.size().x, 22.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 5.0, bg1());
                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let icon_rect = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(13.0, 13.0));
                    let rot = if spin { ctx.input(|i| i.time) as f32 * 4.0 } else { 0.0 };
                    icons::paint_rot(ui.painter(), icon_rect, Icon::Sync, color, rot);
                    let pos = pos2(rect.left() + 22.0, rect.center().y - galley.size().y / 2.0);
                    ui.painter().galley(pos, galley, color);
                    if spin {
                        ctx.request_repaint();
                    }
                    if resp.on_hover_text(tip).clicked() {
                        acts.push(if matches!(status, Status::Conflict(_)) { Act::ShowConflicts } else { Act::SyncNow });
                    }
                });
            });
    }

    // ---- ribbon ----------------------------------------------------------------------

    fn ui_ribbon(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        egui::SidePanel::left("ribbon")
            .exact_width(RIBBON_W)
            .resizable(false)
            .show_separator_line(true)
            .frame(Frame::new().fill(bg0_h()))
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let k = cmd_key();
                    if icon_button(ui, Icon::PanelLeft, &trf("Mostrar u ocultar el panel lateral ({}\\)", &[&k]), self.sidebar_open).clicked() {
                        acts.push(Act::ToggleSidebar);
                    }
                    ui.add_space(6.0);
                    if icon_button(ui, Icon::Zap, &trf("Paleta de comandos ({}P)", &[&k]), false).clicked() {
                        acts.push(Act::OpenPalette);
                    }
                    if icon_button(ui, Icon::NewNote, &trf("Nueva nota ({}N)", &[&k]), false).clicked() {
                        acts.push(Act::NewNote(None));
                    }
                    if icon_button(ui, Icon::Search, &trf("Buscar en las notas ({}⇧F)", &[&k]), false).clicked() {
                        acts.push(Act::SetPanel(Panel::Search));
                    }
                });
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    ui.add_space(4.0); // centred with the vault name (38 px footer)
                    if icon_button(ui, Icon::Settings, &trf("Ajustes ({},)", &[&cmd_key()]), false).clicked() {
                        acts.push(Act::OpenSettings);
                    }
                });
            });
    }

    // ---- side panel ---------------------------------------------------------------------

    fn ui_sidebar(&mut self, ctx: &Context, acts: &mut Vec<Act>, progress: f32) {
        let settled = progress >= 0.999;
        let panel = egui::SidePanel::left("sidebar");
        let panel = if settled {
            panel.default_width(self.sidebar_w).width_range(200.0..=520.0).resizable(true)
        } else {
            panel.exact_width((self.sidebar_w * progress).max(1.0)).resizable(false)
        };
        let resp = panel
            .frame(Frame::new().fill(bg0_h()))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.allocate_ui(vec2(ui.available_width(), TAB_H), |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.add_space(8.0);
                        if icon_button(ui, Icon::Files, tr("Archivos"), self.panel == Panel::Files).clicked() {
                            acts.push(Act::SetPanel(Panel::Files));
                        }
                        ui.add_space(4.0);
                        if icon_button(ui, Icon::Search, tr("Buscar"), self.panel == Panel::Search).clicked() {
                            acts.push(Act::SetPanel(Panel::Search));
                        }
                    });
                });
                match self.panel {
                    Panel::Files => self.ui_files(ui, acts),
                    Panel::Search => self.ui_search(ui, acts),
                }
            });
        let w = resp.response.rect.width();
        if settled && (w - self.sidebar_w).abs() > 1.0 {
            self.sidebar_w = w;
            self.state_dirty = true;
        }
    }

    fn ui_files(&self, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.allocate_ui(vec2(ui.available_width(), 32.0), |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(8.0);
                if icon_button(ui, Icon::NewNote, &trf("Nueva nota ({}N)", &[&cmd_key()]), false).clicked() {
                    acts.push(Act::NewNote(None));
                }
                if icon_button(ui, Icon::FolderPlus, tr("Nueva carpeta"), false).clicked() {
                    acts.push(Act::NewFolder(self.vault.root.clone()));
                }
                if icon_button(ui, Icon::ChevronsUpDown, tr("Contraer todas las carpetas"), false).clicked() {
                    acts.push(Act::CollapseAll);
                }
            });
        });
        let footer_h = 38.0;
        let scroll_h = (ui.available_height() - footer_h).max(60.0);
        egui::ScrollArea::vertical()
            .id_salt("files_scroll")
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(2.0);
                if self.vault.tree.is_empty() {
                    ui.add_space(14.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(16.0);
                        ui.label(RichText::new(tr("Esta carpeta aún no tiene notas.")).size(13.0).color(fg4()));
                    });
                } else {
                    self.tree_ui(ui, &self.vault.tree, 0, acts);
                }
                // the empty space is the vault root: drop here or right click
                let free = vec2(ui.available_width(), ui.available_height().max(48.0));
                let (_, root) = ui.allocate_exact_size(free, Sense::click());
                if let Some(from) = root.dnd_release_payload::<PathBuf>() {
                    acts.push(Act::Move((*from).clone(), self.vault.root.clone()));
                }
                root.context_menu(|ui| {
                    ui.set_width(210.0);
                    if bubble::menu_item(ui, Icon::NewNote, tr("Nueva nota"), false) {
                        acts.push(Act::NewNote(None));
                        ui.close();
                    }
                    if bubble::menu_item(ui, Icon::FolderPlus, tr("Nueva carpeta"), false) {
                        acts.push(Act::NewFolder(self.vault.root.clone()));
                        ui.close();
                    }
                });
            });
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), footer_h), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(rect, 0.0, bg1());
        }
        ui.painter()
            .line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, bg1()));
        ui.painter().text(
            pos2(rect.left() + 16.0, rect.center().y),
            Align2::LEFT_CENTER,
            format!("{}  ⏷", self.current.name),
            FontId::new(13.0, theme::bold()),
            fg3(),
        );
        let resp = resp.on_hover_text(self.vault.root.display().to_string());
        egui::Popup::menu(&resp).show(|ui| {
            for (i, v) in self.vaults.iter().enumerate() {
                if ui.selectable_label(v.path == self.current.path, &v.name).clicked() {
                    acts.push(Act::SwitchVault(i));
                }
            }
            ui.separator();
            if ui.button(tr("Gestionar vaults…")).clicked() {
                acts.push(Act::OpenSettings);
            }
        });
    }

    fn tree_ui(&self, ui: &mut Ui, nodes: &[Node], depth: usize, acts: &mut Vec<Act>) {
        let mut ordered: Vec<_> = nodes.iter().collect();
        ordered.sort_by(|a, b| {
            let pin = self.pinned.contains(&b.path).cmp(&self.pinned.contains(&a.path));
            if !pin.is_eq() { return pin; }
            let dir = b.dir.cmp(&a.dir);
            if !dir.is_eq() { return dir; }
            let date = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
            let order = match self.prefs.sort_order {
                1 => date(&b.path).cmp(&date(&a.path)),
                2 => std::fs::metadata(&b.path).and_then(|m| m.created()).ok().cmp(&std::fs::metadata(&a.path).and_then(|m| m.created()).ok()),
                _ => std::cmp::Ordering::Equal,
            };
            order.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        for n in ordered {
            let row_h = if self.prefs.compact_sidebar { 21.0 } else { ROW_H };
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::click_and_drag());
            resp.dnd_set_drag_payload(n.path.clone());
            let target = if n.dir { Some(n.path.as_path()) } else { n.path.parent() };
            if let (Some(from), Some(to)) = (resp.dnd_release_payload::<PathBuf>(), target) {
                acts.push(Act::Move((*from).clone(), to.to_path_buf()));
            }
            if n.dir && resp.dnd_hover_payload::<PathBuf>().is_some() {
                ui.painter().rect_stroke(rect.shrink2(vec2(6.0, 1.0)), 5.0, Stroke::new(1.0, orange()), egui::StrokeKind::Inside);
            }
            let active = !n.dir && self.tabs.get(self.active).is_some_and(|t| t.path == n.path);
            let hovered = resp.hovered();
            let hl = rect.shrink2(vec2(6.0, 1.0));
            let id = Id::new(("tree_hover", &n.path));
            let hover = ui.ctx().animate_bool_with_time(id, hovered, 0.14);
            let selected = ui.ctx().animate_bool_with_time(id.with("active"), active, 0.16);
            let fill = settings::mix_tab_color(settings::mix_tab_color(bg0_h(), bg1(), hover), bg2(), selected);
            ui.painter().rect_filled(hl, 5.0, fill);
            let p = ui.painter_at(rect);
            for d in 0..depth {
                let gx = rect.left() + 18.0 + d as f32 * 16.0 + 6.0;
                p.line_segment([pos2(gx, rect.top()), pos2(gx, rect.bottom())], Stroke::new(1.0, bg1()));
            }
            let x0 = rect.left() + 14.0 + depth as f32 * 16.0;
            let expanded = n.dir && self.expanded.contains(&n.path);
            if n.dir {
                let icon = if expanded { Icon::ChevronDown } else { Icon::ChevronRight };
                let r = Rect::from_center_size(pos2(x0 + 6.0, rect.center().y), vec2(14.0, 14.0));
                icons::paint(&p, r, icon, if hovered { fg1() } else { fg4() });
            }
            let mut color = if active {
                fg0()
            } else if hovered {
                fg1()
            } else {
                fg2()
            };
            let mark = self.mark_of(&n.path);
            let icon_rect = Rect::from_center_size(pos2(x0 + 25.0, rect.center().y), vec2(14.0, 14.0));
            let mut text_x = x0 + 18.0;
            if self.paint_mark(&p, &mark.icon, icon_rect, mark.color.unwrap_or_else(fg3)) {
                text_x += 20.0;
            } else if let Some(c) = mark.color {
                color = c;
            }
            p.text(
                pos2(text_x, rect.center().y),
                Align2::LEFT_CENTER,
                &n.name,
                FontId::proportional(13.5),
                color,
            );
            if self.pinned.contains(&n.path) {
                icons::paint(&p, Rect::from_center_size(pos2(rect.right() - 13.0, rect.center().y), vec2(12.0, 12.0)), Icon::Pin, fg4());
            }
            if resp.clicked() {
                if n.dir {
                    acts.push(Act::ToggleFolder(n.path.clone()));
                } else {
                    acts.push(Act::Open(n.path.clone()));
                }
            }
            if self.picker.as_ref().or(self.confirm_delete.as_ref()) == Some(&n.path) {
                self.anchor.set(Some(pos2(rect.right() - 6.0, rect.center().y)));
            }
            resp.context_menu(|ui| {
                ui.set_width(210.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                let mut item = |ui: &mut Ui, icon: Icon, label: &str, act: Act| {
                    if bubble::menu_item(ui, icon, label, matches!(act, Act::AskDelete(_))) {
                        acts.push(act);
                        ui.close();
                    }
                };
                let path = n.path.clone();
                if n.dir {
                    item(ui, Icon::NewNote, tr("Nueva nota aquí"), Act::NewNote(Some(path.clone())));
                    item(ui, Icon::FolderPlus, tr("Nueva carpeta aquí"), Act::NewFolder(path.clone()));
                    item(ui, Icon::Pencil, tr("Renombrar…"), Act::RenameFolder(path.clone()));
                } else {
                    item(ui, Icon::Open, tr("Abrir"), Act::Open(path.clone()));
                }
                if !n.dir {
                    item(ui, Icon::Pin, if self.pinned.contains(&path) { tr("Desfijar nota") } else { tr("Fijar nota") }, Act::TogglePin(path.clone()));
                }
                item(ui, Icon::Brush, tr("Icono y color…"), Act::PickIcon(path.clone()));
                ui.separator();
                let label = if n.dir { tr("Eliminar carpeta…") } else { tr("Eliminar…") };
                item(ui, Icon::Trash, label, Act::AskDelete(path));
            });
            if expanded {
                self.tree_ui(ui, &n.children, depth + 1, acts);
            }
        }
    }

    fn ui_search(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            Frame::new()
                .fill(bg1())
                .corner_radius(6.0)
                .inner_margin(Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.search.query)
                            .hint_text(RichText::new(tr("Buscar en las notas…")).color(bg4()))
                            .font(FontId::proportional(13.5))
                            .frame(false)
                            .margin(Margin::ZERO)
                            .desired_width(ui.available_width() - 12.0),
                    );
                    if self.search.focus {
                        r.request_focus();
                        self.search.focus = false;
                    }
                });
        });
        if self.search.query != self.search.last {
            self.search.last = self.search.query.clone();
            self.run_search();
        }
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .id_salt("search_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.search.results.is_empty() && self.search.query.trim().chars().count() >= 2 {
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.label(RichText::new(tr("Sin resultados")).size(13.0).color(fg4()));
                    });
                }
                for (path, rel, snippets) in &self.search.results {
                    let h = 26.0 + snippets.len() as f32 * 18.0 + 6.0;
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(rect.shrink2(vec2(6.0, 1.0)), 5.0, bg1());
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let p = ui.painter_at(rect.shrink2(vec2(10.0, 0.0)));
                    p.text(
                        pos2(rect.left() + 16.0, rect.top() + 13.0),
                        Align2::LEFT_CENTER,
                        rel,
                        FontId::new(13.5, theme::bold()),
                        fg1(),
                    );
                    for (i, s) in snippets.iter().enumerate() {
                        p.text(
                            pos2(rect.left() + 16.0, rect.top() + 33.0 + i as f32 * 18.0),
                            Align2::LEFT_CENTER,
                            s,
                            FontId::proportional(12.5),
                            fg4(),
                        );
                    }
                    if resp.clicked() {
                        acts.push(Act::Open(path.clone()));
                    }
                }
            });
    }

    // ---- tabs ---------------------------------------------------------------------------

    fn ui_tabs(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let tab_h = if self.prefs.compact_tabs { 28.0 } else { TAB_H };
        egui::TopBottomPanel::top("tabs")
            .exact_height(tab_h)
            .show_separator_line(false)
            .frame(Frame::new().fill(bg0_h()))
            .show(ctx, |ui| {
                let show_numbers = self.prefs.always_shortcuts || ui.input(|i| {
                    if cfg!(target_os = "macos") { i.modifiers.mac_cmd } else { i.modifiers.ctrl }
                });
                let strip = ui.max_rect();
                let n = self.tabs.len();
                let plus_w = 34.0;
                let avail = strip.width() - 12.0 - plus_w - 8.0;
                let w = if n == 0 { 0.0 } else { (avail / n as f32).clamp(96.0, 210.0) };
                let mut x = strip.left() + 8.0;
                let radius = CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 };
                for (i, tab) in self.tabs.iter().enumerate() {
                    let rect = Rect::from_min_size(pos2(x, strip.top() + 5.0), vec2(w - 2.0, tab_h - 5.0));
                    x += w;
                    let active = i == self.active;
                    let resp = ui.interact(rect, Id::new(("tab", tab.id)), Sense::click());
                    let close = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), vec2(18.0, 18.0));
                    let close_resp = ui.interact(close, Id::new(("tabx", tab.id)), Sense::click());
                    let hovered = resp.hovered() || close_resp.hovered();
                    let selected = ctx.animate_bool_with_time(Id::new(("tab_selected", tab.id)), active, 0.16);
                    let hover = ctx.animate_bool_with_time(Id::new(("tab_hover", tab.id)), hovered, 0.12);
                    let fill = settings::mix_tab_color(bg0_h(), bg1(), hover);
                    ui.painter().rect_filled(rect, radius, settings::mix_tab_color(fill, bg0(), selected));
                    let color = if active {
                        fg0()
                    } else if hovered {
                        fg1()
                    } else {
                        fg4()
                    };
                    let mark = self.mark_of(&tab.path);
                    let icon_rect = Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), vec2(13.0, 13.0));
                    let shift = if show_numbers && i < 9 {
                        let badge = Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), vec2(13.0, 13.0));
                        ui.painter().rect_filled(badge, 3.0, bg2());
                        ui.painter().text(badge.center(), Align2::CENTER_CENTER, (i + 1).to_string(), FontId::new(9.0, theme::bold()), fg1());
                        18.0
                    } else if self.paint_mark(ui.painter(), &mark.icon, icon_rect, mark.color.unwrap_or_else(fg3)) {
                        18.0
                    } else { 0.0 };
                    let color = if shift == 0.0 { mark.color.unwrap_or(color) } else { color };
                    let galley = ui.painter().layout_no_wrap(stem(&tab.path), FontId::proportional(13.0), color);
                    let clip = Rect::from_min_max(
                        pos2(rect.left() + 12.0 + shift, rect.top()),
                        pos2(rect.right() - 28.0, rect.bottom()),
                    );
                    let pos = pos2(clip.left(), rect.center().y - galley.size().y / 2.0);
                    ui.painter_at(clip).galley(pos, galley, color);
                    if active || hovered {
                        if close_resp.hovered() {
                            ui.painter().rect_filled(close, 5.0, bg2());
                        }
                        icons::paint(
                            ui.painter(),
                            Rect::from_center_size(close.center(), vec2(12.0, 12.0)),
                            Icon::Close,
                            if close_resp.hovered() { fg0() } else { fg4() },
                        );
                    }
                    if hovered {
                        ctx.set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if close_resp.clicked() || resp.middle_clicked() {
                        acts.push(Act::CloseTab(i));
                    } else if resp.clicked() {
                        acts.push(Act::Activate(i));
                    }
                }
                let plus = Rect::from_center_size(pos2(x + 14.0, strip.center().y + 2.0), vec2(26.0, 26.0));
                let r = ui.interact(plus, Id::new("newtab"), Sense::click());
                if r.hovered() {
                    ui.painter().rect_filled(plus, 6.0, bg1());
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(plus.center(), vec2(15.0, 15.0)),
                    Icon::Plus,
                    if r.hovered() { fg0() } else { fg4() },
                );
                if r.on_hover_text(trf("Nueva nota ({}N)", &[&cmd_key()])).clicked() {
                    acts.push(Act::NewNote(None));
                }
            });
    }

    // ---- central area -----------------------------------------------------------------------

    fn ui_empty(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        let h = ui.available_height();
        let k = cmd_key();
        ui.vertical_centered(|ui| {
            ui.add_space(h * 0.27);
            ui.label(RichText::new(tr("No hay ninguna nota abierta")).size(20.0).color(fg3()));
            ui.add_space(14.0);
            if link(ui, &trf("Crear una nota nueva ({}N)", &[&k])) {
                acts.push(Act::NewNote(None));
            }
            if link(ui, &trf("Ir a una nota ({}O)", &[&k])) {
                acts.push(Act::OpenSwitcher);
            }
        });
    }

    fn ui_note(&mut self, ui: &mut Ui, ctx: &Context, acts: &mut Vec<Act>) {
        let idx = self.active.min(self.tabs.len() - 1);
        let App { tabs, vault, .. } = &mut *self;
        let tab = &mut tabs[idx];
        let tab_id = tab.id;

        // header: note path and reading/editing button
        let (hrect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
        let rel = vault.rel_path(&tab.path);
        let crumb = rel.trim_end_matches(".md").replace('/', "   /   ");
        ui.painter().text(hrect.center(), Align2::CENTER_CENTER, crumb, FontId::proportional(13.0), fg4());
        let btn = Rect::from_center_size(pos2(hrect.right() - 24.0, hrect.center().y), vec2(28.0, 28.0));
        let br = ui.interact(btn, Id::new("modebtn"), Sense::click());
        if br.hovered() {
            ui.painter().rect_filled(btn, 6.0, bg1());
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        let (icon, tip) = if tab.read {
            (Icon::Pencil, trf("Editar ({}E)", &[&cmd_key()]))
        } else {
            (Icon::Book, trf("Vista de lectura ({}E)", &[&cmd_key()]))
        };
        icons::paint(
            ui.painter(),
            Rect::from_center_size(btn.center(), vec2(17.0, 17.0)),
            icon,
            if br.hovered() { fg0() } else { fg4() },
        );
        if br.on_hover_text(tip).clicked() {
            acts.push(Act::ToggleRead);
        }

        self.find_bar(ui, ctx, idx);
        let prefs = self.prefs.clone();
        let App { tabs, vault, focus_title, select_title, focus_editor, typed, last_activity, find, complete, .. } = &mut *self;
        let tab = &mut tabs[idx];

        let mut rename: Option<String> = None;
        let mut open_link: Option<String> = None;
        let mut md_action: Option<MdAction> = None;
        let mut edited = false;
        let mut typed_now = 0usize;

        egui::ScrollArea::vertical()
            .id_salt(("scroll", tab_id))
            .auto_shrink([false, false])
            .show_viewport(ui, |ui, viewport| {
                let avail = ui.available_width();
                let col_w = (avail - 48.0).clamp(260.0, prefs.column_width.clamp(300.0, 1200.0));
                let side = ((avail - col_w) / 2.0).max(0.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(side);
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        ui.add_space(26.0);

                        // inline title (renames the file)
                        let tid = Id::new(("title", tab_id));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut tab.title)
                                .id(tid)
                                .font(FontId::new(33.0, theme::bold()))
                                .text_color(fg0())
                                .frame(false)
                                .margin(Margin::ZERO)
                                .desired_width(col_w)
                                .hint_text(RichText::new(tr("Título")).color(bg3())),
                        );
                        if *focus_title {
                            r.request_focus();
                            *focus_title = false;
                        }
                        if *select_title && r.has_focus() {
                            if let Some(mut st) = TextEditState::load(ctx, tid) {
                                let n = tab.title.chars().count();
                                st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(n))));
                                st.store(ctx, tid);
                                *select_title = false;
                            }
                        }
                        if r.lost_focus() {
                            let (enter, esc) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
                            let cur = stem(&tab.path);
                            if esc {
                                tab.title = cur;
                            } else if tab.title.trim() != cur {
                                rename = Some(tab.title.clone());
                            }
                            if enter {
                                // or the editor, focused in this same frame, would also get it
                                ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
                                *focus_editor = true;
                            }
                        }
                        ui.add_space(10.0);

                        if !tab.read {
                            let eid = Id::new(("editor", tab_id));
                            let mut action = None;
                            if prefs.format_bar {
                                ui.horizontal(|ui| {
                                    for (label, marker) in [("B", "**"), ("I", "*"), ("</>", "`"), ("S̶", "~~")] {
                                        if ui.button(label).clicked() { action = Some(bubble::EditorAction::Format(marker)); }
                                    }
                                });
                            }
                            if *focus_editor {
                                ctx.memory_mut(|m| m.request_focus(eid));
                                *focus_editor = false;
                            }
                            let mut changed = false;
                            if ctx.memory(|m| m.has_focus(eid)) {
                                if prefs.autocomplete { changed |= extras::complete_keys(ctx, eid, &mut tab.text, complete); }
                                changed |= editor_keys(ctx, eid, &mut tab.text, prefs.autocomplete);
                            }
                            let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
                                let mut job = md_highlight::layout(buf.as_str(), wrap);
                                for section in &mut job.sections {
                                    section.format.font_id.size *= prefs.editor_size.clamp(10.0, 32.0) / BODY;
                                    if prefs.monospace { section.format.font_id.family = egui::FontFamily::Monospace; }
                                    if let Some(h) = section.format.line_height.as_mut() { *h *= prefs.editor_size.clamp(10.0, 32.0) / BODY * prefs.line_spacing.clamp(1.0, 2.5) / LINE; }
                                }
                                if let Some(f) = find.as_ref() {
                                    md_highlight::mark(&mut job, &f.marks(buf.as_str()));
                                }
                                ui.fonts_mut(|f| f.layout_job(job))
                            };
                            let min_h = (viewport.height() - 150.0).max(260.0);
                            let before = TextEditState::load(ctx, eid).and_then(|s| s.cursor.char_range());
                            let mut out = egui::TextEdit::multiline(&mut tab.text)
                                .id(eid)
                                .frame(false)
                                .margin(Margin::ZERO)
                                .desired_width(col_w)
                                .lock_focus(true)
                                .min_size(vec2(col_w, min_h))
                                .layouter(&mut layouter)
                                .show(ui);
                            if prefs.line_numbers {
                                let mut index = 0;
                                for (line, content) in tab.text.split('\n').enumerate() {
                                    let cursor = egui::text::CCursor::new(index);
                                    let y = out.galley_pos.y + out.galley.pos_from_cursor(cursor).top();
                                    ui.painter().text(pos2(out.galley_pos.x - 8.0, y), Align2::RIGHT_TOP, (line + 1).to_string(), FontId::monospace(11.0), fg4());
                                    index += content.chars().count() + 1;
                                }
                            }
                            // egui moves the cursor on right click too: inside the selection, keep it
                            let right_click = out.response.contains_pointer()
                                && ui.input(|i| i.pointer.secondary_down() || i.pointer.secondary_released());
                            if let Some(old) = before.filter(|r| right_click && !r.is_empty()) {
                                let [a, b] = old.sorted_cursors();
                                if out.cursor_range.is_some_and(|r| (a.index..=b.index).contains(&r.primary.index)) {
                                    out.state.cursor.set_char_range(Some(old));
                                    out.state.clone().store(ctx, eid);
                                    ctx.request_repaint();
                                }
                            }
                            let has_selection = out.state.cursor.char_range().is_some_and(|r| !r.is_empty());
                            out.response.context_menu(|ui| {
                                if let Some(choice) = bubble::editor_menu(ui, has_selection) { action = Some(choice); }
                            });
                            if let Some(action) = action {
                                ctx.memory_mut(|m| m.request_focus(eid));
                                if let Some(mut st) = TextEditState::load(ctx, eid) {
                                    if let Some(range) = st.cursor.char_range() {
                                        let [a, b] = range.sorted_cursors();
                                        let (a, b) = (a.index, b.index);
                                        let edit = match action {
                                            bubble::EditorAction::Format(marker) => Some(editing::wrap_selection(&tab.text, a, b, marker)),
                                            bubble::EditorAction::Copy => {
                                                let selected: String = tab.text.chars().skip(a).take(b - a).collect();
                                                if !selected.is_empty() { ctx.copy_text(selected); }
                                                None
                                            }
                                            bubble::EditorAction::Paste => arboard::Clipboard::new().and_then(|mut c| c.get_text()).ok().map(|text| {
                                                let cursor = a + text.chars().count();
                                                editing::Edit { from: a, to: b, with: text, sel: (cursor, cursor) }
                                            }),
                                        };
                                        if let Some(edit) = edit {
                                            editing::apply(&mut tab.text, &edit);
                                            st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(edit.sel.0), CCursor::new(edit.sel.1))));
                                            st.store(ctx, eid);
                                            changed = true;
                                        }
                                    }
                                }
                            }
                            if out.response.changed() {
                                changed = true;
                                typed_now = ui.input(|i| {
                                    i.events
                                        .iter()
                                        .map(|e| if let Event::Text(t) = e { t.chars().count() } else { 0 })
                                        .sum()
                                });
                            }
                            if let Some(f) = find.as_mut() {
                                extras::jump_to_match(ui, ctx, eid, &out, &tab.text, f);
                            }
                            if prefs.autocomplete { changed |= extras::complete_popup(ctx, eid, &out, &mut tab.text, vault, complete); }
                            if changed {
                                tab.dirty = true;
                                tab.modified = true;
                                tab.last_edit = Instant::now();
                                tab.parsed = None;
                                tab.recount();
                                edited = true;
                            }
                            if out.response.clicked() && ui.input(|i| i.modifiers.command) {
                                if let Some(r) = out.cursor_range {
                                    open_link = editing::wikilink_at(&tab.text, r.primary.index);
                                }
                            }
                        } else {
                            let h = {
                                let mut s = DefaultHasher::new();
                                tab.text.hash(&mut s);
                                s.finish()
                            };
                            if tab.parsed.as_ref().map(|p| p.0) != Some(h) {
                                tab.parsed = Some((h, md_render::parse(&tab.text)));
                            }
                            if let Some((_, blocks)) = &tab.parsed {
                                md_action = md_render::show(ui, blocks, prefs.reader_size.clamp(10.0, 32.0) / BODY, prefs.line_spacing.clamp(1.0, 2.5) / LINE);
                            }
                        }
                        ui.add_space(90.0);
                    });
                });
            });

        if edited {
            *typed += typed_now;
            *last_activity = Instant::now();
        }
        if let Some(n) = rename {
            acts.push(Act::Rename(tab_id, n));
        }
        if let Some(l) = open_link {
            acts.push(Act::OpenWiki(l));
        }
        if let Some(MdAction::Toggle(at)) = md_action {
            if extras::toggle_task(&mut tab.text, at) {
                tab.dirty = true;
                tab.modified = true;
                tab.last_edit = Instant::now();
                tab.parsed = None;
                tab.recount();
                *typed += 1;
                *last_activity = Instant::now();
            }
        }
        match md_action {
            Some(MdAction::Wiki(w)) => acts.push(Act::OpenWiki(w)),
            Some(MdAction::Url(u)) => acts.push(Act::OpenUrl(u)),
            Some(MdAction::Toggle(_)) | None => {}
        }
    }

    // ---- overlays ----------------------------------------------------------------------

    fn ui_overlays(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        self.ui_confirm_delete(ctx, acts);
        self.ui_switcher(ctx, acts);
        self.ui_palette(ctx, acts);
        if self.pending_close.is_some() {
            egui::Window::new(tr("Cerrar nota")).collapsible(false).resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
                    ui.label(tr("La nota se ha modificado. ¿Cerrar y guardar?"));
                    ui.horizontal(|ui| {
                        if ui.button(tr("Cerrar")).clicked() { acts.push(Act::FinishClose(true)); }
                        if ui.button(tr("Cancelar")).clicked() { acts.push(Act::FinishClose(false)); }
                    });
                });
        }
        self.ui_name_dialog(ctx, acts);
        self.ui_picker(ctx, acts);
        self.ui_conflicts(ctx, acts);
        self.ui_settings(ctx, acts);
        self.draw_toasts(ctx, TAB_H + 12.0);
    }

    fn draw_toasts(&self, ctx: &Context, top: f32) {
        if !self.toasts.is_empty() {
            egui::Area::new(Id::new("toasts"))
                .order(Order::Tooltip)
                .anchor(Align2::RIGHT_TOP, vec2(-16.0, top))
                .interactable(false)
                .show(ctx, |ui| {
                    for (msg, _) in &self.toasts {
                        Frame::new()
                            .fill(bg1())
                            .stroke(Stroke::new(1.0, bg2()))
                            .corner_radius(8.0)
                            .inner_margin(Margin::symmetric(14, 10))
                            .show(ui, |ui| {
                                ui.set_max_width(360.0);
                                ui.label(RichText::new(msg).size(13.5).color(fg1()));
                            });
                        ui.add_space(6.0);
                    }
                });
        }
    }

    fn switcher_results(&self, query: &str) -> Vec<(String, PathBuf)> {
        let q = query.trim();
        if q.is_empty() {
            let mut v: Vec<&NoteRef> = self
                .recent
                .iter()
                .filter_map(|p| self.vault.notes.iter().find(|n| &n.path == p))
                .collect();
            for n in &self.vault.notes {
                if v.len() >= 10 {
                    break;
                }
                if !v.iter().any(|x| x.path == n.path) {
                    v.push(n);
                }
            }
            v.truncate(10);
            return v.into_iter().map(|n| (n.rel.clone(), n.path.clone())).collect();
        }
        let mut scored: Vec<(i32, &NoteRef)> = self
            .vault
            .notes
            .iter()
            .filter_map(|n| fuzzy::score(q, &n.rel).map(|s| (s, n)))
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored
            .into_iter()
            .take(10)
            .map(|(_, n)| (n.rel.clone(), n.path.clone()))
            .collect()
    }

    fn ui_switcher(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some(mut sw) = self.switcher.take() else { return };
        let (down, up, enter, esc) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        if esc {
            return;
        }
        let results = self.switcher_results(&sw.query);
        if down && !results.is_empty() {
            sw.sel = (sw.sel + 1).min(results.len() - 1);
        }
        if up {
            sw.sel = sw.sel.saturating_sub(1);
        }
        if enter {
            if let Some((_, p)) = results.get(sw.sel) {
                acts.push(Act::Open(p.clone()));
            }
            return;
        }
        sw.sel = sw.sel.min(results.len().saturating_sub(1));

        ctx.layer_painter(egui::LayerId::new(Order::Middle, Id::new("switcher_dim")))
            .rect_filled(ctx.content_rect(), 0.0, Color32::from_black_alpha(120));

        let query_before = sw.query.clone();
        let mut chosen = false;
        let moved = ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
        let shadow = ctx.style().visuals.popup_shadow;
        let area = egui::Area::new(Id::new("switcher"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 84.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(bg0())
                    .stroke(Stroke::new(1.0, bg2()))
                    .corner_radius(10.0)
                    .shadow(shadow)
                    .show(ui, |ui| {
                        ui.set_width(580.0);
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut sw.query)
                                .hint_text(RichText::new(tr("Escribe el nombre de una nota…")).color(bg4()))
                                .font(FontId::proportional(16.0))
                                .frame(false)
                                .margin(Margin::symmetric(18, 14))
                                .desired_width(f32::INFINITY),
                        );
                        if sw.fresh {
                            r.request_focus();
                            sw.fresh = false;
                        }
                        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                        ui.painter().rect_filled(line, 0.0, bg1());
                        ui.add_space(4.0);
                        if results.is_empty() {
                            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                            ui.painter().text(
                                pos2(rect.left() + 18.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                tr("No hay ninguna nota que coincida"),
                                FontId::proportional(14.0),
                                fg4(),
                            );
                        }
                        for (i, (rel, path)) in results.iter().enumerate() {
                            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
                            if resp.hovered() && moved {
                                sw.sel = i;
                            }
                            if i == sw.sel {
                                ui.painter().rect_filled(rect.shrink2(vec2(6.0, 1.0)), 6.0, bg1());
                            }
                            let (folder, name) = match rel.rsplit_once('/') {
                                Some((f, n)) => (f, n),
                                None => ("", rel.as_str()),
                            };
                            ui.painter().text(
                                pos2(rect.left() + 18.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                name,
                                FontId::proportional(14.5),
                                fg1(),
                            );
                            if !folder.is_empty() {
                                ui.painter().text(
                                    pos2(rect.right() - 18.0, rect.center().y),
                                    Align2::RIGHT_CENTER,
                                    folder,
                                    FontId::proportional(12.5),
                                    fg4(),
                                );
                            }
                            if resp.clicked() {
                                acts.push(Act::Open(path.clone()));
                                chosen = true;
                            }
                        }
                        ui.add_space(4.0);
                        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            CornerRadius { nw: 0, ne: 0, sw: 10, se: 10 },
                            bg0_h(),
                        );
                        ui.painter().text(
                            pos2(rect.left() + 18.0, rect.center().y),
                            Align2::LEFT_CENTER,
                            tr("↑↓ para navegar      ↵ para abrir      esc para cerrar"),
                            FontId::proportional(12.0),
                            fg4(),
                        );
                    });
            });
        if sw.query != query_before {
            sw.sel = 0;
        }
        let outside = ctx.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer.interact_pos().is_some_and(|p| !area.response.rect.contains(p))
        });
        if !chosen && !outside {
            self.switcher = Some(sw);
        }
    }


}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_empty_folder_gets_a_subfolder() {
        let base = std::env::temp_dir().join(format!("notes-vd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        assert_eq!(new_vault_dir(Some(&base), "Clase"), base);
        std::fs::write(base.join("x.txt"), "x").unwrap();
        assert_eq!(new_vault_dir(Some(&base), "Clase"), base.join("Clase"));
        std::fs::create_dir_all(base.join("Clase")).unwrap();
        std::fs::write(base.join("Clase/a.md"), "a").unwrap();
        assert_eq!(new_vault_dir(Some(&base), "Clase"), base.join("Clase 2"));
        let _ = std::fs::remove_dir_all(&base);
    }


}

impl App {
    fn ui_confirm_delete(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some(p) = self.confirm_delete.clone() else { return };
        let outside = bubble::bubble(ctx, "confirm_delete", self.anchor.get(), |ui| {
            ui.set_width(290.0);
            ui.label(RichText::new(trf("¿Eliminar «{}»?", &[&stem(&p)])).size(15.0).color(fg0()));
            ui.add_space(6.0);
            let detail = if p.is_dir() {
                tr("Se borrará la carpeta con TODO su contenido, también los ficheros que no son notas. Lo que no esté en git se pierde.")
            } else {
                tr("La nota se borrará del disco. Si ya estaba sincronizada, podrás recuperarla desde el historial de git.")
            };
            ui.label(RichText::new(detail).size(12.5).color(fg3()));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let delete = egui::Button::new(RichText::new(tr("Eliminar")).color(bg0_h()).strong()).fill(red());
                if ui.add(delete.min_size(vec2(90.0, 28.0))).clicked() {
                    acts.push(Act::DeleteConfirmed(p.clone()));
                }
                if ui.add(egui::Button::new(tr("Cancelar")).min_size(vec2(90.0, 28.0))).clicked() {
                    acts.push(Act::CancelDelete);
                }
            });
        });
        if outside || ctx.input(|i| i.key_pressed(Key::Escape)) {
            acts.push(Act::CancelDelete);
        }
    }
}
