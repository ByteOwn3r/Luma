//! VS Code style command palette: `>` for commands; without it, opens notes.

use super::*;

const WIDTH: f32 = 600.0;
const ROW: f32 = 32.0;
const VISIBLE: f32 = 11.0;

pub(super) struct Palette {
    query: String,
    selected: usize,
    fresh: bool,
    /// Keys read at the start of the frame, before anyone else sees them.
    step: i32,
    enter: bool,
    escape: bool,
}

impl Palette {
    pub(super) fn new() -> Self {
        Palette { query: ">".into(), selected: 0, fresh: true, step: 0, enter: false, escape: false }
    }

    pub(super) fn read_keys(&mut self, ctx: &Context) {
        ctx.input_mut(|i| {
            self.step = i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown) as i32
                - i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp) as i32;
            self.enter = i.consume_key(Modifiers::NONE, Key::Enter);
            self.escape = i.consume_key(Modifiers::NONE, Key::Escape);
        });
    }
}

struct Entry {
    label: String,
    keys: Vec<&'static str>,
    act: Act,
    recent: bool,
}

/// Keys of a shortcut, one per drawn keycap.
fn keys(k: &[&'static str]) -> Vec<&'static str> {
    k.iter()
        .map(|&x| match x {
            "cmd" if cfg!(target_os = "macos") => "⌘",
            "cmd" => "Ctrl",
            "shift" => "⇧",
            other => other,
        })
        .collect()
}

impl App {
    fn commands(&self) -> Vec<Entry> {
        let mut out: Vec<Entry> = Vec::new();
        let mut add = |label: String, k: &[&'static str], act: Act| out.push(Entry { label, keys: keys(k), act, recent: false });
        let note = self.tabs.get(self.active);

        add(format!("{}: {}", tr("Archivo"), tr("Nueva nota")).into(), &["cmd", "N"], Act::NewNote(None));
        add(format!("{}: {}", tr("Archivo"), tr("Nueva carpeta")).into(), &[], Act::NewFolder(self.vault.root.clone()));
        add(format!("{}: {}", tr("Archivo"), tr("Abrir nota…")).into(), &["cmd", "O"], Act::OpenSwitcher);
        if let Some(t) = note {
            add(format!("{}: {}", tr("Archivo"), tr("Guardar")).into(), &["cmd", "S"], Act::SaveNow);
            add(format!("{}: {}", tr("Archivo"), tr("Renombrar la nota actual")).into(), &[], Act::RenameNote);
            add(format!("{}: {}", tr("Archivo"), tr("Eliminar la nota actual…")).into(), &[], Act::AskDelete(t.path.clone()));
            add(format!("{}: {}", tr("Pestañas"), tr("Cerrar la actual")).into(), &["cmd", "W"], Act::CloseTab(self.active));
            add(format!("{}: {}", tr("Pestañas"), tr("Siguiente")).into(), &["Ctrl", "Tab"], Act::NextTab);
            add(format!("{}: {}", tr("Pestañas"), tr("Anterior")).into(), &["Ctrl", "shift", "Tab"], Act::PrevTab);
            add(format!("{}: {}", tr("Buscar"), tr("En la nota")).into(), &["cmd", "F"], Act::Find);
            let mode = if t.read { format!("{}: {}", tr("Ver"), tr("Volver a edición")) } else { format!("{}: {}", tr("Ver"), tr("Vista de lectura")) };
            add(mode.into(), &["cmd", "E"], Act::ToggleRead);
        }
        add(format!("{}: {}", tr("Buscar"), tr("En todas las notas")).into(), &["cmd", "shift", "F"], Act::SetPanel(Panel::Search));
        add(format!("{}: {}", tr("Ver"), tr("Explorador de archivos")).into(), &[], Act::SetPanel(Panel::Files));
        add(format!("{}: {}", tr("Ver"), tr("Mostrar u ocultar el panel lateral")).into(), &["cmd", "\\"], Act::ToggleSidebar);
        add(format!("{}: {}", tr("Ver"), tr("Contraer todas las carpetas")).into(), &[], Act::CollapseAll);
        if self.current.git {
            add(format!("{}: {}", "Git", tr("Sincronizar ahora")).into(), &[], Act::SyncNow);
        }
        if matches!(self.git.status(), Status::Conflict(_)) {
            add(format!("{}: {}", "Git", tr("Resolver conflictos")).into(), &[], Act::ShowConflicts);
        }
        for (i, v) in self.vaults.iter().enumerate() {
            if v.path != self.current.path {
                add(format!("Vault: {}", trf("Cambiar a {}", &[&v.name])), &[], Act::SwitchVault(i));
            }
        }
        add(format!("{}: {}", "Vault", tr("Crear o abrir…")).into(), &[], Act::NewVault);
        add(format!("{}: {}", "Vault", tr("Gestionar")).into(), &[], Act::SettingsAt(SettingsTab::Vaults));
        add(format!("{}: {}", "Vault", tr("Mostrar la carpeta en el sistema")).into(), &[], Act::OpenFolder);
        add(format!("{}: {}", tr("Preferencias"), tr("Ver la bienvenida")), &[], Act::Welcome(Some(0)));
        let current = theme::current_id();
        for (i, t) in self.themes.iter().enumerate() {
            if t.id != current {
                add(format!("{}: {}", tr("Tema"), t.name), &[], Act::SetTheme(i));
            }
        }
        add(format!("{}: {}", tr("Tema"), tr("Crear uno nuevo…")).into(), &[], Act::NewTheme);
        add(format!("{}: {}", tr("Preferencias"), tr("Abrir ajustes")).into(), &["cmd", ","], Act::SettingsAt(SettingsTab::Theme));
        out
    }

    /// Entries to show: commands if it starts with `>`, notes otherwise.
    fn palette_entries(&self, query: &str) -> Vec<Entry> {
        let Some(filter) = query.strip_prefix('>') else {
            return self
                .switcher_results(query)
                .into_iter()
                .map(|(rel, path)| Entry { label: rel, keys: vec![], act: Act::Open(path), recent: false })
                .collect();
        };
        let filter = filter.trim();
        let mut scored: Vec<(usize, i32, Entry)> = self
            .commands()
            .into_iter()
            .filter_map(|mut e| {
                let score = fuzzy::score(filter, &e.label)?;
                let rank = self.recent_commands.iter().position(|c| *c == e.label);
                e.recent = rank.is_some();
                // no filter: recents on top; when filtering, the match decides
                let first = if filter.is_empty() { rank.unwrap_or(usize::MAX) } else { 0 };
                Some((first, score, e))
            })
            .collect();
        scored.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
        scored.into_iter().map(|x| x.2).collect()
    }

    pub(super) fn ui_palette(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some(mut p) = self.palette.take() else { return };
        if p.escape {
            return;
        }
        let entries = self.palette_entries(&p.query);
        let n = entries.len();
        if n > 0 {
            p.selected = (p.selected.min(n - 1) as i32 + p.step).rem_euclid(n as i32) as usize;
        }
        let mut chosen = (p.enter && n > 0).then_some(p.selected);
        let follow = p.step != 0;
        (p.step, p.enter) = (0, false);
        let moved = ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
        let before = p.query.clone();
        let shadow = ctx.style().visuals.window_shadow;
        let width = WIDTH.min(ctx.content_rect().width() - 40.0);

        let area = egui::Area::new(Id::new("palette"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 52.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(bg0_h())
                    .stroke(Stroke::new(1.0, bg2()))
                    .corner_radius(10.0)
                    .inner_margin(Margin::same(8))
                    .shadow(shadow)
                    .show(ui, |ui| {
                        ui.set_width(width);
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        let id = Id::new("palette_input");
                        Frame::new()
                            .fill(bg0())
                            .stroke(Stroke::new(1.0, yellow()))
                            .corner_radius(7.0)
                            .inner_margin(Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                let r = ui.add(
                                    egui::TextEdit::singleline(&mut p.query)
                                        .id(id)
                                        .font(FontId::proportional(15.0))
                                        .text_color(fg1())
                                        .frame(false)
                                        .margin(Margin::ZERO)
                                        .desired_width(f32::INFINITY),
                                );
                                r.request_focus();
                                // the cursor after the initial ">"
                                if p.fresh {
                                    let mut st = TextEditState::load(ctx, id).unwrap_or_default();
                                    st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(p.query.chars().count()))));
                                    st.store(ctx, id);
                                    p.fresh = false;
                                }
                            });
                        ui.add_space(8.0);
                        if entries.is_empty() {
                            ui.label(RichText::new(format!("   {}", tr("No hay resultados"))).size(13.5).color(fg4()));
                            ui.add_space(6.0);
                            return;
                        }
                        // height also set as minimum: the Area remembers the size of the previous filtering
                        let height = (ROW * VISIBLE).min(ctx.content_rect().height() - 170.0);
                        egui::ScrollArea::vertical()
                            .max_height(height)
                            .min_scrolled_height(height)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for (i, e) in entries.iter().enumerate() {
                                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
                                    if resp.hovered() && moved {
                                        p.selected = i;
                                    }
                                    let on = i == p.selected;
                                    if on {
                                        ui.painter().rect_filled(rect, 6.0, bg1());
                                        if follow {
                                            resp.scroll_to_me(None);
                                        }
                                    }
                                    if resp.clicked() {
                                        chosen = Some(i);
                                    }
                                    palette_row(ui, rect, e, on);
                                }
                            });
                    });
            });

        if p.query != before {
            p.selected = 0;
        }
        if let Some(i) = chosen {
            if let Some(e) = self.palette_entries(&before).into_iter().nth(i) {
                if before.starts_with('>') {
                    self.recent_commands.retain(|c| *c != e.label);
                    self.recent_commands.insert(0, e.label);
                    self.recent_commands.truncate(5);
                    self.state_dirty = true;
                }
                // these two need the settings window open first
                match e.act {
                    Act::NewVault => acts.push(Act::SettingsAt(SettingsTab::Vaults)),
                    Act::NewTheme => acts.push(Act::SettingsAt(SettingsTab::Theme)),
                    _ => {}
                }
                acts.push(e.act);
            }
            return;
        }
        let outside = ctx.input(|i| {
            i.pointer.primary_pressed() && i.pointer.interact_pos().is_some_and(|q| !area.response.rect.contains(q))
        });
        if !outside {
            self.palette = Some(p);
        }
    }
}

/// Name on the left; on the right, the "recently used" label and the shortcut keys.
fn palette_row(ui: &Ui, rect: Rect, e: &Entry, on: bool) {
    let mut right = rect.right() - 14.0;
    for key in e.keys.iter().rev() {
        let galley = ui.painter().layout_no_wrap((*key).to_owned(), FontId::proportional(12.0), fg2());
        let w = (galley.size().x + 12.0).max(22.0);
        let cap = Rect::from_min_max(pos2(right - w, rect.center().y - 10.0), pos2(right, rect.center().y + 10.0));
        ui.painter().rect(cap, 4.0, bg0(), Stroke::new(1.0, bg2()), egui::StrokeKind::Inside);
        let at = cap.center() - galley.size() / 2.0;
        ui.painter().galley(at, galley, fg2());
        right -= w + 5.0;
    }
    if e.recent {
        right = ui
            .painter()
            .text(pos2(right - 6.0, rect.center().y), Align2::RIGHT_CENTER, tr("usado hace poco"), FontId::proportional(12.0), fg4())
            .left();
    }
    let clip = Rect::from_min_max(rect.min, pos2(right - 8.0, rect.bottom()));
    ui.painter_at(clip).text(
        pos2(rect.left() + 16.0, rect.center().y),
        Align2::LEFT_CENTER,
        &e.label,
        FontId::proportional(14.0),
        if on { fg0() } else { fg3() },
    );
}
