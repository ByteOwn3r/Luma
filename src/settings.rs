//! Tabbed settings window, plus the vault and theme dialogs.

use super::*;
use eframe::egui::Vec2;

const SETTINGS_SIZE: [f32; 2] = [680.0, 500.0];
/// List height: keeps the bottom button at the same spot in every tab.
const LIST_H: f32 = 270.0;
const BUTTON_W: f32 = 220.0;

pub(super) fn settings_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("ajustes")
}

/// I/O slider: left is off, right is on.
fn toggle_switch(ui: &mut Ui, value: &mut bool, label: &str) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    let track = Rect::from_center_size(pos2(rect.right() - 23.0, rect.center().y), vec2(46.0, 22.0));
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(14.0), fg1());
    // The knob covers I when off and O when on.
    let enabled = *value;
    let progress = ui.ctx().animate_bool_with_time(response.id.with("slide"), enabled, 0.18);
    let track_color = mix(bg3(), green(), progress);
    ui.painter().rect_filled(track, 11.0, track_color);
    let knob = pos2(track.left() + 11.0 + 24.0 * progress, track.center().y);
    ui.painter().circle_filled(knob, 8.5, Color32::BLACK);
    for (x, label) in [(track.left() + 11.0, "I"), (track.right() - 11.0, "O")] {
        ui.painter().text(pos2(x, track.center().y), Align2::CENTER_CENTER, label,
            FontId::new(10.0, theme::bold()), Color32::BLACK);
    }
    if response.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    response
}

fn dim(ctx: &Context, id: &str, order: Order) {
    ctx.layer_painter(egui::LayerId::new(order, Id::new(id)))
        .rect_filled(ctx.content_rect(), 0.0, Color32::from_black_alpha(110));
}

fn modal(ctx: &Context, id: &str, order: Order, add: impl FnOnce(&mut Ui)) {
    egui::Window::new(id)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .order(order)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .frame(Frame::window(&ctx.style()).inner_margin(Margin::same(20)))
        .show(ctx, add);
}

pub(super) fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(18.0).color(fg0()));
    ui.add_space(10.0);
}

fn primary(ui: &mut Ui, text: &str) -> bool {
    primary_w(ui, text, 0.0)
}

fn primary_w(ui: &mut Ui, text: &str, width: f32) -> bool {
    ui.add(egui::Button::new(RichText::new(text).color(bg0_h()).strong()).fill(orange()).min_size(vec2(width, 28.0)))
        .clicked()
}

fn swatches(ui: &mut Ui, p: &theme::Palette) {
    for col in [p.bg0, p.fg1, p.orange, p.green, p.blue] {
        let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
        ui.painter().circle(r.center(), 6.5, col, Stroke::new(1.0, bg4()));
    }
}

pub(super) fn mix_tab_color(a: Color32, b: Color32, t: f32) -> Color32 {
    mix(a, b, t)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Colour picker row; returns true if it changed.
fn color_row(ui: &mut Ui, label: &str, c: &mut Color32) -> bool {
    let changed = bubble::color_circle(ui, c);
    ui.label(label);
    ui.end_row();
    changed
}

impl App {
    /// Settings live in their own OS window: it can be moved and minimised, not resized.
    pub(super) fn ui_settings(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        if self.settings.is_none() {
            return;
        }
        let builder = egui::ViewportBuilder::default()
            .with_title(format!("{} — Luma", tr("Ajustes")))
            .with_inner_size(SETTINGS_SIZE)
            .with_min_inner_size(SETTINGS_SIZE)
            .with_max_inner_size(SETTINGS_SIZE)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_minimize_button(true);
        ctx.show_viewport_immediate(settings_id(), builder, |ctx, _class| self.settings_window(ctx, acts));
    }

    fn settings_window(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some(mut st) = self.settings.take() else { return };
        let popup_open = st.vault.is_some() || st.theme.is_some();

        egui::CentralPanel::default()
            .frame(Frame::new().fill(bg0()).inner_margin(Margin::same(20)))
            .show(ctx, |ui| {
                if popup_open {
                    ui.disable();
                }
                let tabs = [
                    (SettingsTab::General, Icon::Settings, tr("General")),
                    (SettingsTab::Editor, Icon::Pencil, tr("Editor")),
                    (SettingsTab::Theme, Icon::Brush, tr("Tema")),
                    (SettingsTab::Vaults, Icon::Safe, tr("Vaults")),
                    (SettingsTab::Language, Icon::Flag, tr("Idioma")),
                    (SettingsTab::Icons, Icon::Shapes, tr("Iconos")),
                ];
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(150.0);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for (tab, icon, name) in tabs {
                            let (rect, resp) = ui.allocate_exact_size(vec2(150.0, 34.0), Sense::click());
                            let active = st.tab == tab;
                            let selected = ui.ctx().animate_bool_with_time(resp.id.with("selected"), active, 0.16);
                            let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
                            let fill = mix(mix(bg0(), bg1(), hover), bg2(), selected);
                            ui.painter().rect_filled(rect, 7.0, fill);
                            let color = if active { fg0() } else { fg3() };
                            let at = Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(17.0, 17.0));
                            icons::paint(ui.painter(), at, icon, color);
                            ui.painter().text(pos2(rect.left() + 34.0, rect.center().y), Align2::LEFT_CENTER, name, FontId::proportional(14.0), color);
                            if resp.clicked() { st.tab = tab; }
                        }
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        match st.tab {
                            SettingsTab::Editor | SettingsTab::General => {
                                let mut p = self.prefs.clone();
                                let mut reader = self.open_reader;
                                let mut hide = self.hide_counts;
                                egui::ScrollArea::vertical().id_salt(st.tab as u8).max_height(LIST_H + 36.0).show(ui, |ui| {
                                    if st.tab == SettingsTab::Editor {
                                        heading(ui, tr("Editor"));
                                        ui.add(egui::Slider::new(&mut p.editor_size, 10.0..=32.0).text(tr("Tamaño del editor")));
                                        toggle_switch(ui, &mut p.monospace, tr("Fuente monoespaciada"));
                                        ui.add(egui::Slider::new(&mut p.line_spacing, 1.0..=2.5).text(tr("Interlineado")));
                                        ui.add(egui::Slider::new(&mut p.column_width, 300.0..=1200.0).text(tr("Ancho de escritura")));
                                        toggle_switch(ui, &mut p.line_numbers, tr("Mostrar números de línea"));
                                        toggle_switch(ui, &mut p.autocomplete, tr("Autocompletar listas y checkboxes"));
                                        toggle_switch(ui, &mut p.format_bar, tr("Mostrar barra de formato"));
                                        ui.separator();
                                        ui.add(egui::Slider::new(&mut p.reader_size, 10.0..=32.0).text(tr("Tamaño del lector")));
                                        toggle_switch(ui, &mut reader, tr("Abrir notas en modo lector"));
                                        toggle_switch(ui, &mut hide, tr("Ocultar contador de palabras y caracteres"));
                                    } else {
                                        heading(ui, tr("General"));
                                        toggle_switch(ui, &mut p.restore_session, tr("Recordar sesión al abrir"));
                                        toggle_switch(ui, &mut p.confirm_close, tr("Confirmar al cerrar notas con cambios pendientes"));
                                        toggle_switch(ui, &mut p.confirm_delete, tr("Confirmar antes de eliminar notas"));
                                        ui.horizontal(|ui| {
                                            ui.label(tr("Ordenar notas"));
                                            egui::ComboBox::from_id_salt("sort_notes").selected_text([tr("Nombre"), tr("Modificación"), tr("Creación")][usize::from(p.sort_order.min(2))])
                                                .show_ui(ui, |ui| {
                                                    for (i, label) in [tr("Nombre"), tr("Modificación"), tr("Creación")].into_iter().enumerate() {
                                                        ui.selectable_value(&mut p.sort_order, i as u8, label);
                                                    }
                                                });
                                        });
                                        ui.separator();
                                        heading(ui, tr("Apariencia"));
                                        let scale_id = Id::new("ui_scale_draft");
                                        let mut scale = ui.data(|d| d.get_temp::<f32>(scale_id)).unwrap_or(p.ui_scale);
                                        let slider = ui.add(egui::Slider::new(&mut scale, 0.8..=1.5).step_by(0.05).text(tr("Escala de interfaz")));
                                        if slider.dragged() { ui.data_mut(|d| d.insert_temp(scale_id, scale)); }
                                        if slider.drag_stopped() || (slider.changed() && !slider.dragged()) {
                                            p.ui_scale = scale;
                                            ui.data_mut(|d| d.remove::<f32>(scale_id));
                                        }
                                        toggle_switch(ui, &mut p.compact_tabs, tr("Pestañas compactas"));
                                        toggle_switch(ui, &mut p.compact_sidebar, tr("Panel lateral compacto"));
                                        toggle_switch(ui, &mut p.always_shortcuts, tr("Mostrar atajos de pestañas siempre"));
                                    }
                                });
                                if p != self.prefs { acts.push(Act::SetPreferences(p)); }
                                if reader != self.open_reader { acts.push(Act::SetOpenReader(reader)); }
                                if hide != self.hide_counts { acts.push(Act::SetHideCounts(hide)); }
                            }
                            SettingsTab::Theme => self.tab_theme(ui, acts),
                            SettingsTab::Vaults => self.tab_vaults(ui, acts),
                            SettingsTab::Language => tab_language(ui, acts),
                            SettingsTab::Icons => {
                                heading(ui, tr("Iconos"));
                                // same height as the lists of the other tabs, so the button lines up
                                ui.vertical(|ui| {
                                    ui.set_height(LIST_H);
                                    ui.label(RichText::new(tr("Para las notas nuevas")).size(13.0).color(fg4()));
                                    ui.add_space(8.0);
                                    self.mark_editor(ui, &self.default_mark, None, acts);
                                });
                                ui.add_space(8.0);
                                if primary(ui, tr("Importar iconos SVG")) {
                                    acts.push(Act::ImportIcons);
                                }
                            }
                        }
                    });
                });
            });

        if popup_open {
            dim(ctx, "settings_dim", Order::Middle);
        }
        if let Some(form) = &mut st.vault {
            self.vault_dialog(ctx, form, acts);
        }
        if let Some(form) = &mut st.theme {
            theme_dialog(ctx, form, acts);
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            acts.push(if st.vault.is_some() {
                Act::CancelVault
            } else if st.theme.is_some() {
                Act::CancelTheme
            } else {
                Act::CloseSettings
            });
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::W)) || ctx.input(|i| i.viewport().close_requested()) {
            acts.push(Act::CloseSettings);
        }
        self.draw_toasts(ctx, 12.0);
        self.settings = Some(st);
    }

    fn tab_theme(&self, ui: &mut Ui, acts: &mut Vec<Act>) {
        heading(ui, tr("Tema"));
        let current = theme::current_id();
        egui::ScrollArea::vertical().id_salt("themes").max_height(LIST_H).auto_shrink([false, false]).show(ui, |ui| {
            for (i, t) in self.themes.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.set_height(28.0);
                    if ui.radio(t.id == current, &t.name).clicked() {
                        acts.push(Act::SetTheme(i));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(10.0);
                        if t.custom {
                            if ui.small_button(tr("Borrar")).clicked() {
                                acts.push(Act::DeleteTheme(i));
                            }
                            if ui.small_button(tr("Editar")).clicked() {
                                acts.push(Act::EditTheme(i));
                            }
                            ui.add_space(6.0);
                        }
                        swatches(ui, &t.pal);
                    });
                });
            }
        });
        ui.add_space(8.0);
        if primary(ui, tr("+ Crear nuevo tema")) {
            acts.push(Act::NewTheme);
        }
    }

    fn tab_vaults(&self, ui: &mut Ui, acts: &mut Vec<Act>) {
        heading(ui, tr("Vaults"));
        egui::ScrollArea::vertical().id_salt("vaults").max_height(LIST_H).auto_shrink([false, false]).show(ui, |ui| {
            for (i, v) in self.vaults.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.set_height(28.0);
                    let active = v.path == self.current.path;
                    if ui.radio(active, &v.name).on_hover_text(v.path.display().to_string()).clicked() {
                        acts.push(Act::SwitchVault(i));
                    }
                    let kind = match (v.git, v.push) {
                        (false, _) => tr("sin git"),
                        (true, false) => tr("git local"),
                        _ => "git + GitHub",
                    };
                    ui.label(RichText::new(kind).size(12.0).color(fg4()));
                    if ui.small_button(tr("Editar")).clicked() {
                        acts.push(Act::EditVault(i));
                    }
                    if !active && ui.small_button(tr("Quitar")).on_hover_text(tr("No borra los ficheros")).clicked() {
                        acts.push(Act::RemoveVault(i));
                    }
                });
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary_w(ui, tr("+ Crear vault"), BUTTON_W) {
                acts.push(Act::NewVault);
            }
            if ui.add(egui::Button::new(tr("Abrir carpeta actual")).min_size(vec2(BUTTON_W, 28.0))).clicked() {
                acts.push(Act::OpenFolder);
            }
        });
    }

    fn vault_dialog(&self, ctx: &Context, form: &mut Form, acts: &mut Vec<Act>) {
        modal(ctx, "vault_dialog", Order::Foreground, |ui| {
            ui.set_width(420.0);
            let editing = form.editing.is_some();
            heading(ui, if editing { tr("Editar vault") } else { tr("Nuevo vault") });
            if !editing {
                ui.horizontal(|ui| {
                    if ui.selectable_label(!form.existing, tr("Crear nuevo")).clicked() && form.existing {
                        form.existing = false;
                        form.folder = None;
                    }
                    if ui.selectable_label(form.existing, tr("Abrir carpeta con Markdown")).clicked() && !form.existing {
                        form.existing = true;
                        form.folder = None;
                    }
                });
                ui.add_space(8.0);
            }
            ui.add(egui::TextEdit::singleline(&mut form.name).hint_text(tr("Nombre")).desired_width(f32::INFINITY));
            ui.add_space(8.0);
            if !editing {
                let label = if form.existing { tr("Elegir carpeta…") } else { tr("Ubicar carpeta de notas…") };
                if ui.button(label).clicked() {
                    acts.push(Act::PickFolder(form.existing));
                }
            }
            let shown = match &form.folder {
                Some(d) => d.display().to_string(),
                None if form.existing => tr("Ninguna carpeta elegida").into(),
                None => tr("Por defecto, dentro de la carpeta de datos de Notas").into(),
            };
            ui.label(RichText::new(shown).size(12.0).color(fg4()));
            if !editing && !form.existing && form.folder.is_some() {
                ui.label(RichText::new(tr("Si no está vacía, se creará dentro una carpeta con el nombre del vault.")).size(12.0).color(fg4()));
            }
            ui.add_space(8.0);
            toggle_switch(ui, &mut form.git, tr("Usar git (historial)"));
            if form.git {
                toggle_switch(ui, &mut form.push, tr("Subir a GitHub"));
                if form.push {
                    ui.add(egui::TextEdit::singleline(&mut form.remote).hint_text(tr("usuario/repo o URL")).desired_width(f32::INFINITY));
                }
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let ok = if editing { tr("Guardar") } else if form.existing { tr("Abrir") } else { tr("Crear") };
                if primary(ui, ok) {
                    acts.push(Act::SaveVault);
                }
                if ui.button(tr("Cancelar")).clicked() {
                    acts.push(Act::CancelVault);
                }
            });
        });
    }
}

pub(super) fn tab_language(ui: &mut Ui, acts: &mut Vec<Act>) {
    heading(ui, tr("Idioma"));
    egui::ScrollArea::vertical().id_salt("languages").max_height(LIST_H + 30.0).auto_shrink([false, false]).show(ui, |ui| {
        // two plain columns: a Grid would stay invisible until a second repaint of this window
        ui.spacing_mut().item_spacing.y = 14.0;
        let half = i18n::LANGUAGES.len().div_ceil(2);
        ui.columns(2, |columns| {
            for (i, (code, name, _)) in i18n::LANGUAGES.iter().enumerate() {
                if columns[i / half].radio(i18n::current() == *code, *name).clicked() {
                    acts.push(Act::SetLanguage(code));
                }
            }
        });
    });
}

fn theme_dialog(ctx: &Context, form: &mut ThemeForm, acts: &mut Vec<Act>) {
    // no dimming, so the live preview stays visible
    modal(ctx, "theme_dialog", Order::Foreground, |ui| {
        ui.set_width(380.0);
        heading(ui, if form.editing { tr("Editar tema") } else { tr("Nuevo tema") });
        ui.add(egui::TextEdit::singleline(&mut form.theme.name).hint_text(tr("Nombre")).desired_width(f32::INFINITY));
        ui.add_space(6.0);
        let mut changed = toggle_switch(ui, &mut form.theme.dark, tr("Tema oscuro")).changed();
        ui.add_space(6.0);
        let p = &mut form.theme.pal;
        egui::Grid::new("theme_colors").num_columns(4).spacing([10.0, 8.0]).show(ui, |ui| {
            // two columns of (colour, name)
            let pair = |ui: &mut Ui, a: &str, ca: &mut Color32, b: &str, cb: &mut Color32| {
                let x = bubble::color_circle(ui, ca);
                ui.label(a);
                let y = bubble::color_circle(ui, cb);
                ui.label(b);
                ui.end_row();
                (x, y)
            };
            let (a, b) = pair(ui, tr("Fondo"), &mut p.bg0, tr("Barra lateral"), &mut p.bg0_h);
            changed |= a || b;
            let (a, b) = pair(ui, tr("Resalte"), &mut p.bg1, tr("Selección"), &mut p.bg2);
            changed |= a || b;
            let (text, muted) = pair(ui, tr("Texto"), &mut p.fg1, tr("Texto tenue"), &mut p.fg4);
            if text {
                p.fg0 = p.fg1;
                p.fg2 = mix(p.fg1, p.bg0, 0.1);
            }
            if text || muted {
                p.fg3 = mix(p.fg1, p.fg4, 0.5);
                p.gray = mix(p.fg4, p.bg0, 0.15);
                p.bg4 = mix(p.fg4, p.bg0, 0.35);
                p.bg3 = mix(p.fg4, p.bg0, 0.55);
            }
            changed |= text || muted;
            let (a, b) = pair(ui, tr("Título 1"), &mut p.orange, tr("Título 2"), &mut p.yellow);
            changed |= a || b;
            let (a, b) = pair(ui, tr("Título 3"), &mut p.green, "Wikilinks", &mut p.aqua);
            changed |= a || b;
            let (a, b) = pair(ui, tr("Enlaces"), &mut p.blue, tr("Etiquetas"), &mut p.purple);
            changed |= a || b;
            changed |= color_row(ui, tr("Peligro"), &mut p.red);
        });
        if changed {
            theme::set_theme(ctx, &form.theme);
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if primary(ui, tr("Guardar")) {
                acts.push(Act::SaveTheme);
            }
            if ui.button(tr("Cancelar")).clicked() {
                acts.push(Act::CancelTheme);
            }
        });
    });
}
