//! Painting note and folder icons, and the controls that choose them.

use super::*;

const WHITE_UV: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1.0, 1.0) };

impl App {
    pub(super) fn mark_of(&self, path: &Path) -> Mark {
        self.marks.get(&self.vault.rel_path(path)).cloned().unwrap_or_default()
    }

    /// Draws an icon tinted with `color`; rendered once and cached. False if it does not exist.
    pub(super) fn paint_mark(&self, painter: &egui::Painter, name: &str, rect: Rect, color: Color32) -> bool {
        if name.is_empty() {
            return false;
        }
        let mut cache = self.icon_cache.borrow_mut();
        let texture = cache.entry(name.to_owned()).or_insert_with(|| {
            let image = marks::rasterize(&self.marks.icon_source(name)?, 48)?;
            Some(painter.ctx().load_texture(name, image, egui::TextureOptions::LINEAR))
        });
        let Some(texture) = texture else { return false };
        painter.image(texture.id(), rect, WHITE_UV, color);
        true
    }

    pub(super) fn set_mark(&mut self, target: Option<PathBuf>, mark: Mark) {
        match target {
            Some(path) => {
                let rel = self.vault.rel_path(&path);
                self.marks.set(&rel, mark);
                self.unsynced = true;
                self.last_activity = Instant::now();
            }
            None => {
                self.default_mark = mark;
                self.state_dirty = true;
            }
        }
    }

    /// New notes start with the default icon and colour.
    pub(super) fn mark_new_note(&mut self, path: &Path) {
        if !self.default_mark.is_empty() {
            let rel = self.vault.rel_path(path);
            self.marks.set(&rel, self.default_mark.clone());
        }
    }

    pub(super) fn reload_marks(&mut self) {
        self.marks = Marks::load(&self.vault.root);
        self.icon_cache.borrow_mut().clear();
    }

    /// Icon grid plus colour, for one item (`Some`) or the default of new notes (`None`).
    pub(super) fn mark_editor(&self, ui: &mut Ui, current: &Mark, target: Option<&Path>, acts: &mut Vec<Act>) {
        let pick = |mark: Mark, acts: &mut Vec<Act>| acts.push(Act::SetMark(target.map(Path::to_path_buf), mark));
        let tint = current.color.unwrap_or_else(fg1);
        if ui.selectable_label(current.icon.is_empty(), tr("Sin icono")).clicked() {
            pick(Mark { icon: String::new(), ..current.clone() }, acts);
        }
        ui.add_space(6.0);
        egui::ScrollArea::vertical().id_salt("icon_grid").max_height(150.0).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for name in self.marks.icon_names() {
                    let (rect, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
                    let chosen = current.icon == name;
                    if chosen || resp.hovered() {
                        ui.painter().rect_filled(rect, 6.0, if chosen { bg2() } else { bg1() });
                    }
                    self.paint_mark(ui.painter(), &name, rect.shrink(7.0), tint);
                    let resp = resp.on_hover_text(&name);
                    if resp.clicked() {
                        pick(Mark { icon: name.clone(), ..current.clone() }, acts);
                    }
                    // your own icons can be deleted, from Settings only
                    if target.is_none() && Marks::is_custom(&name) {
                        resp.context_menu(|ui| {
                            if bubble::menu_item(ui, Icon::Trash, tr("Eliminar"), true) {
                                acts.push(Act::DeleteIcon(name.clone()));
                                ui.close();
                            }
                        });
                    }
                }
            });
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(tr("Color"));
            let mut color = tint;
            if bubble::color_circle(ui, &mut color) {
                pick(Mark { color: Some(color), ..current.clone() }, acts);
            }
            let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
            let custom = current.color.is_some();
            if custom && resp.hovered() {
                ui.painter().circle_filled(rect.center(), 13.0, bg1());
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            self.paint_mark(ui.painter(), marks::RESET, rect.shrink(5.0), if custom { fg1() } else { bg3() });
            if resp.on_hover_text(tr("Usar el color del tema")).clicked() && custom {
                pick(Mark { color: None, ..current.clone() }, acts);
            }
        });
    }

    pub(super) fn ui_picker(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some(path) = self.picker.clone() else { return };
        let mark = self.mark_of(&path);
        let outside = bubble::bubble(ctx, "icon_picker", self.anchor.get(), |ui| {
            ui.set_width(340.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(stem(&path)).size(16.0).color(fg0()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 6.0, bg1());
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    icons::paint(ui.painter(), rect.shrink(5.0), Icon::Close, fg3());
                    if resp.clicked() {
                        acts.push(Act::ClosePicker);
                    }
                });
            });
            ui.add_space(8.0);
            self.mark_editor(ui, &mark, Some(&path), acts);
        });
        if outside || ctx.input(|i| i.key_pressed(Key::Escape)) {
            acts.push(Act::ClosePicker);
        }
    }
}
