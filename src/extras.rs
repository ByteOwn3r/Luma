//! Find in note, `[[` autocompletion, folders, tasks and conflicts.

use super::*;
use eframe::egui::text_edit::TextEditOutput;
use std::ops::Range;

// ---- find in note ---------------------------------------------------------------------

#[derive(Default)]
pub(super) struct Find {
    query: String,
    current: usize,
    focus: bool,
    jump: bool,
}

/// Matches as character ranges, case insensitive.
fn find_all(text: &str, query: &str) -> Vec<(usize, usize)> {
    let low = |s: &str| -> Vec<char> { s.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect() };
    let (t, q) = (low(text), low(query));
    let mut out = Vec::new();
    let mut i = 0;
    while !q.is_empty() && i + q.len() <= t.len() {
        if t[i..i + q.len()] == q[..] {
            out.push((i, i + q.len()));
            i += q.len();
        } else {
            i += 1;
        }
    }
    out
}

impl Find {
    pub(super) fn marks(&self, text: &str) -> Vec<(Range<usize>, Color32)> {
        find_all(text, &self.query)
            .into_iter()
            .enumerate()
            .map(|(i, (a, b))| {
                let color = yellow().gamma_multiply(if i == self.current { 0.75 } else { 0.3 });
                (editing::byte_of_char(text, a)..editing::byte_of_char(text, b), color)
            })
            .collect()
    }
}

pub(super) fn jump_to_match(ui: &Ui, ctx: &Context, id: Id, out: &TextEditOutput, text: &str, f: &mut Find) {
    if !std::mem::take(&mut f.jump) {
        return;
    }
    let Some(&(a, b)) = find_all(text, &f.query).get(f.current) else { return };
    if let Some(mut st) = TextEditState::load(ctx, id) {
        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
        st.store(ctx, id);
    }
    let rect = out.galley.pos_from_cursor(CCursor::new(a)).translate(out.galley_pos.to_vec2());
    ui.scroll_to_rect(rect, Some(Align::Center));
    ctx.request_repaint();
}

// ---- [[ autocompletion -------------------------------------------------------------------

pub(super) struct Complete {
    /// Character where the text typed after `[[` begins.
    start: usize,
    query: String,
    items: Vec<String>,
    selected: usize,
}

/// If the cursor is right after an unclosed `[[`, returns (start, search text).
fn link_query(text: &str, cursor: usize) -> Option<(usize, String)> {
    let before = &text[..editing::byte_of_char(text, cursor)];
    let line = &before[before.rfind('\n').map_or(0, |i| i + 1)..];
    let q = &line[line.rfind("[[")? + 2..];
    (!q.contains([']', '[', '|', '#'])).then(|| (cursor - q.chars().count(), q.to_owned()))
}

fn accept(ctx: &Context, id: Id, text: &mut String, c: &Complete, index: usize) -> bool {
    let Some(name) = c.items.get(index) else { return false };
    let from = c.start;
    let to = from + c.query.chars().count();
    let closed = text.get(editing::byte_of_char(text, to)..).is_some_and(|r| r.starts_with("]]"));
    let with = if closed { name.clone() } else { format!("{name}]]") };
    let end = from + name.chars().count() + 2;
    editing::apply(text, &Edit { from, to, with, sel: (end, end) });
    if let Some(mut st) = TextEditState::load(ctx, id) {
        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(end))));
        st.store(ctx, id);
    }
    true
}

/// Arrows, Enter and Tab while the list is open (before the editor sees them).
pub(super) fn complete_keys(ctx: &Context, id: Id, text: &mut String, complete: &mut Option<Complete>) -> bool {
    let Some(c) = complete.as_mut() else { return false };
    let n = c.items.len();
    let (down, up, ok) = ctx.input_mut(|i| {
        (
            i.consume_key(Modifiers::NONE, Key::ArrowDown),
            i.consume_key(Modifiers::NONE, Key::ArrowUp),
            i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Tab),
        )
    });
    if down {
        c.selected = (c.selected + 1) % n;
    }
    if up {
        c.selected = (c.selected + n - 1) % n;
    }
    if ok {
        let done = accept(ctx, id, text, c, c.selected);
        *complete = None;
        return done;
    }
    false
}

pub(super) fn complete_popup(
    ctx: &Context,
    id: Id,
    out: &TextEditOutput,
    text: &mut String,
    vault: &Vault,
    complete: &mut Option<Complete>,
) -> bool {
    let cursor = out.cursor_range.map(|r| r.primary.index);
    if out.response.has_focus() {
        let found = cursor.and_then(|c| link_query(text, c));
        *complete = found.and_then(|(start, query)| {
            let mut scored: Vec<(i32, String)> = vault
                .notes
                .iter()
                .filter_map(|n| {
                    let unique = vault.notes.iter().filter(|o| o.name.eq_ignore_ascii_case(&n.name)).count() == 1;
                    fuzzy::score(&query, &n.rel).map(|s| (s, if unique { n.name.clone() } else { n.rel.clone() }))
                })
                .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            let items: Vec<String> = scored.into_iter().take(8).map(|x| x.1).collect();
            let selected = complete.as_ref().filter(|c| c.query == query).map_or(0, |c| c.selected);
            (!items.is_empty()).then(|| Complete { start, query, selected: selected.min(items.len() - 1), items })
        });
    }
    let Some(c) = complete.as_ref() else { return false };
    let at = out
        .galley
        .pos_from_cursor(CCursor::new(c.start))
        .translate(out.galley_pos.to_vec2())
        .left_bottom();
    let mut clicked = None;
    let area = egui::Area::new(Id::new("complete"))
        .order(Order::Foreground)
        .fixed_pos(at + vec2(0.0, 4.0))
        .constrain(true)
        .show(ctx, |ui| {
            Frame::popup(&ctx.style()).show(ui, |ui| {
                ui.set_width(280.0);
                for (i, name) in c.items.iter().enumerate() {
                    if ui.selectable_label(i == c.selected, name).clicked() {
                        clicked = Some(i);
                    }
                }
            });
        });
    if let Some(i) = clicked {
        let done = accept(ctx, id, text, c, i);
        ctx.memory_mut(|m| m.request_focus(id));
        *complete = None;
        return done;
    }
    let over = ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| area.response.rect.contains(p));
    if !out.response.has_focus() && !over {
        *complete = None;
    }
    false
}

// ---- tasks -----------------------------------------------------------------------------------

pub(super) fn toggle_task(text: &mut String, at: usize) -> bool {
    let new = match text.get(at..at + 3) {
        Some("[ ]") => "[x]",
        Some("[x]" | "[X]") => "[ ]",
        _ => return false,
    };
    text.replace_range(at..at + 3, new);
    true
}

// ---- folders ---------------------------------------------------------------------------------

pub(super) struct NameDialog {
    dir: PathBuf,
    rename: bool,
    name: String,
    focus: bool,
}

impl NameDialog {
    pub(super) fn new(dir: PathBuf, rename: bool) -> Self {
        let name = if rename { dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() } else { String::new() };
        NameDialog { dir, rename, name, focus: true }
    }
}

impl App {
    pub(super) fn open_find(&mut self) {
        let Some(t) = self.tabs.get_mut(self.active) else { return };
        t.read = false;
        let f = self.find.get_or_insert_with(Find::default);
        f.focus = true;
        f.jump = true;
    }

    pub(super) fn find_bar(&mut self, ui: &mut Ui, ctx: &Context, idx: usize) {
        let tab = &self.tabs[idx];
        if tab.read {
            return;
        }
        let Some(f) = &mut self.find else { return };
        let total = find_all(&tab.text, &f.query).len();
        f.current = f.current.min(total.saturating_sub(1));
        let mut step = 0isize;
        let mut close = false;
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - 440.0).max(8.0));
            Frame::new().fill(bg1()).corner_radius(8.0).inner_margin(Margin::symmetric(10, 5)).show(ui, |ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut f.query)
                        .id(Id::new("find_input"))
                        .hint_text(tr("Buscar en la nota…"))
                        .desired_width(200.0),
                );
                if std::mem::take(&mut f.focus) {
                    r.request_focus();
                }
                if r.changed() {
                    f.current = 0;
                    f.jump = true;
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    step = if ui.input(|i| i.modifiers.shift) { -1 } else { 1 };
                    r.request_focus();
                }
                let count = if total == 0 { "0/0".to_owned() } else { format!("{}/{total}", f.current + 1) };
                ui.label(RichText::new(count).size(12.0).color(fg4()));
                if ui.small_button("⬆").clicked() {
                    step = -1;
                }
                if ui.small_button("⬇").clicked() {
                    step = 1;
                }
                if ui.small_button("✖").clicked() {
                    close = true;
                }
            });
        });
        if step != 0 && total > 0 {
            f.current = (f.current as isize + step).rem_euclid(total as isize) as usize;
            f.jump = true;
        }
        if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.find = None;
            self.focus_editor = true;
        }
    }

    /// Moves or renames a file or folder and updates tabs and recents.
    fn relocate(&mut self, old: &Path, new: &Path) {
        if old == new {
            return;
        }
        let case_only = old.to_string_lossy().to_lowercase() == new.to_string_lossy().to_lowercase();
        if new.exists() && !case_only {
            self.toast(tr("Ya existe algo con ese nombre en el destino"));
            return;
        }
        self.save_all();
        if let Err(e) = std::fs::rename(old, new) {
            self.toast(trf("No se pudo mover: {}", &[&e]));
            return;
        }
        let moved = |p: &PathBuf| p.strip_prefix(old).ok().map(|rest| if rest.as_os_str().is_empty() { new.to_path_buf() } else { new.join(rest) });
        for t in &mut self.tabs {
            if let Some(p) = moved(&t.path) {
                t.path = p;
                t.title = stem(&t.path);
            }
        }
        for r in &mut self.recent {
            if let Some(p) = moved(r) {
                *r = p;
            }
        }
        self.expanded = self.expanded.iter().map(|p| moved(p).unwrap_or_else(|| p.clone())).collect();
        self.move_pins(old, new);
        self.marks.rename(&self.vault.rel_path(old), &self.vault.rel_path(new));
        self.vault.rescan();
        self.unsynced = true;
        self.last_activity = Instant::now();
        self.state_dirty = true;
    }

    pub(super) fn move_into(&mut self, from: &Path, dir: &Path) {
        let inside = from.starts_with(&self.vault.root) && from != self.vault.root && dir.starts_with(&self.vault.root);
        if !inside || dir.starts_with(from) || from.parent() == Some(dir) {
            return;
        }
        if let Some(name) = from.file_name() {
            self.relocate(from, &dir.join(name));
            self.expanded.insert(dir.to_path_buf());
        }
    }

    pub(super) fn apply_name(&mut self) {
        let Some(d) = &self.name_dialog else { return };
        let Some(name) = vault::sanitize_name(&d.name).filter(|n| !n.starts_with('.')) else {
            self.toast(tr("Nombre no válido"));
            return;
        };
        let (dir, rename) = (d.dir.clone(), d.rename);
        self.name_dialog = None;
        if rename {
            self.relocate(&dir, &dir.with_file_name(name));
        } else if let Err(e) = std::fs::create_dir(dir.join(&name)) {
            self.toast(trf("No se pudo crear la carpeta: {}", &[&e]));
        } else {
            if dir != self.vault.root {
                self.expanded.insert(dir);
            }
            self.vault.rescan();
        }
    }

    pub(super) fn ui_name_dialog(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some(d) = &mut self.name_dialog else { return };
        egui::Window::new("carpeta")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .order(Order::Foreground)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(RichText::new(if d.rename { tr("Renombrar carpeta") } else { tr("Nueva carpeta") }).size(16.0).color(fg0()));
                ui.add_space(6.0);
                let r = ui.add(egui::TextEdit::singleline(&mut d.name).hint_text(tr("Nombre")).desired_width(f32::INFINITY));
                if std::mem::take(&mut d.focus) {
                    r.request_focus();
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(tr("Aceptar")).clicked() || enter {
                        acts.push(Act::NameOk);
                    }
                    if ui.button(tr("Cancelar")).clicked() {
                        acts.push(Act::NameCancel);
                    }
                });
            });
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            acts.push(Act::NameCancel);
        }
    }

    // ---- conflicts ---------------------------------------------------------------------------

    pub(super) fn show_conflicts(&mut self) {
        let list = self.git.shared.conflicts.lock().unwrap().clone();
        if !list.is_empty() {
            self.conflicts = Some(list.into_iter().map(|c| (c, Choice::Both)).collect());
        }
    }

    pub(super) fn ui_conflicts(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some(list) = &mut self.conflicts else { return };
        let screen = ctx.content_rect().size();
        ctx.layer_painter(egui::LayerId::new(Order::Middle, Id::new("conflict_dim")))
            .rect_filled(ctx.content_rect(), 0.0, Color32::from_black_alpha(120));
        egui::Window::new("conflictos")
            .frame(Frame::window(&ctx.style()).inner_margin(Margin::same(18)))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .order(Order::Foreground)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                let width = (screen.x - 100.0).min(860.0);
                ui.set_width(width);
                ui.label(RichText::new(tr("Resolver conflictos")).size(18.0).color(fg0()));
                ui.label(RichText::new(tr("Estas notas se han cambiado en dos sitios. Las líneas distintas van en color.")).size(12.0).color(fg4()));
                ui.add_space(8.0);
                egui::ScrollArea::vertical().max_height((screen.y - 190.0).max(160.0)).show(ui, |ui| {
                    for (n, (c, choice)) in list.iter_mut().enumerate() {
                        ui.label(RichText::new(&c.path).size(14.0).color(yellow()));
                        ui.columns(2, |cols| {
                            side(&mut cols[0], (n, 0), tr("Este equipo"), c.mine.as_deref(), c.theirs.as_deref(), green());
                            side(&mut cols[1], (n, 1), "GitHub", c.theirs.as_deref(), c.mine.as_deref(), blue());
                        });
                        ui.horizontal(|ui| {
                            ui.radio_value(choice, Choice::Mine, tr("Quedarme con la mía"));
                            ui.radio_value(choice, Choice::Theirs, tr("Quedarme con la de GitHub"));
                            if c.mine.is_some() && c.theirs.is_some() {
                                ui.radio_value(choice, Choice::Both, tr("Las dos"));
                            }
                        });
                        ui.add_space(12.0);
                    }
                });
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new(tr("Aplicar y subir")).color(bg0_h()).strong()).fill(orange())).clicked() {
                        acts.push(Act::Resolve);
                    }
                    if ui.button(tr("Más tarde")).clicked() {
                        acts.push(Act::HideConflicts);
                    }
                });
            });
    }
}

fn side(ui: &mut Ui, id: (usize, u8), title: &str, text: Option<&str>, other: Option<&str>, color: Color32) {
    ui.label(RichText::new(title).size(12.0).color(fg3()));
    Frame::new().fill(bg0_h()).corner_radius(6.0).inner_margin(Margin::same(8)).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt(id).max_height(180.0).auto_shrink([false, true]).show(ui, |ui| {
            let Some(text) = text else {
                ui.label(RichText::new(tr("(borrada)")).color(red()));
                return;
            };
            let theirs: HashSet<&str> = other.unwrap_or("").lines().collect();
            for line in text.lines().take(2000) {
                let c = if theirs.contains(line) { fg2() } else { color };
                ui.label(RichText::new(line).monospace().size(12.0).color(c));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_toggle_and_link_query() {
        assert_eq!(find_all("Ñu y ñu", "ñu"), [(0, 2), (5, 7)]);
        let mut t = "- [ ] a".to_owned();
        assert!(toggle_task(&mut t, 2));
        assert_eq!(t, "- [x] a");
        assert_eq!(link_query("ver [[Red", 9), Some((6, "Red".into())));
        assert_eq!(link_query("[[a]] b", 7), None);
        let mut job = md_highlight::layout("**negrita** y texto", 500.0);
        md_highlight::mark(&mut job, &[(2..6, Color32::RED)]);
        let mut end = 0;
        for s in &job.sections {
            assert_eq!(s.byte_range.start, end);
            end = s.byte_range.end;
        }
        assert_eq!(end, job.text.len());
    }
}
