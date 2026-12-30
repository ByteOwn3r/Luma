//! First-run screen: language, theme, default icon and where the notes live.

use super::*;

const STEPS: usize = 4;
const WIDTH: f32 = 580.0;

impl App {
    pub(super) fn ui_welcome(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some(step) = self.welcome else { return };
        egui::CentralPanel::default().frame(Frame::new().fill(bg0())).show(ctx, |ui| {
            let side = ((ui.available_width() - WIDTH) / 2.0).max(16.0);
            let top = ((ui.available_height() - 520.0) / 2.0).max(16.0);
            ui.add_space(top);
            ui.horizontal_top(|ui| {
                ui.add_space(side);
                ui.vertical(|ui| {
                    ui.set_width(WIDTH.min(ui.available_width()));
                    ui.label(RichText::new(tr("Bienvenido a Notas")).font(FontId::new(30.0, theme::bold())).color(fg0()));
                    ui.label(RichText::new(tr("Elige cómo quieres verla. Todo se puede cambiar luego en Ajustes.")).color(fg3()));
                    ui.add_space(22.0);
                    ui.vertical(|ui| {
                        ui.set_height(350.0);
                        match step {
                            0 => settings::tab_language(ui, acts),
                            1 => self.welcome_themes(ui, acts),
                            2 => {
                                settings::heading(ui, tr("Iconos"));
                                ui.label(RichText::new(tr("Para las notas nuevas")).color(fg4()));
                                ui.add_space(8.0);
                                self.mark_editor(ui, &self.default_mark, None, acts);
                            }
                            _ => {
                                settings::heading(ui, tr("Tus notas"));
                                ui.label(RichText::new(&self.current.name).size(16.0).color(fg1()));
                                ui.label(RichText::new(self.vault.root.display().to_string()).size(12.0).color(fg4()));
                                ui.add_space(14.0);
                                if ui.button(tr("+ Crear vault")).clicked() {
                                    acts.push(Act::SettingsAt(SettingsTab::Vaults));
                                    acts.push(Act::NewVault);
                                }
                            }
                        }
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button(tr("Saltar")).clicked() {
                            acts.push(Act::Welcome(None));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let last = step + 1 == STEPS;
                            let next = egui::Button::new(RichText::new(if last { tr("Empezar") } else { tr("Siguiente") }).color(bg0_h()).strong());
                            if ui.add(next.fill(orange()).min_size(vec2(120.0, 30.0))).clicked() {
                                acts.push(Act::Welcome((!last).then_some(step + 1)));
                            }
                            if step > 0 && ui.add(egui::Button::new(tr("Atrás")).min_size(vec2(90.0, 30.0))).clicked() {
                                acts.push(Act::Welcome(Some(step - 1)));
                            }
                        });
                    });
                    // progress dots
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
                    for i in 0..STEPS {
                        let x = rect.center().x + (i as f32 - (STEPS as f32 - 1.0) / 2.0) * 16.0;
                        ui.painter().circle_filled(pos2(x, rect.center().y), 4.0, if i == step { orange() } else { bg3() });
                    }
                });
            });
        });
    }

    fn welcome_themes(&self, ui: &mut Ui, acts: &mut Vec<Act>) {
        settings::heading(ui, tr("Tema"));
        let current = theme::current_id();
        egui::ScrollArea::vertical().id_salt("welcome_themes").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                for (i, t) in self.themes.iter().enumerate() {
                    // a small preview painted with the theme's own colours
                    let (rect, resp) = ui.allocate_exact_size(vec2(182.0, 64.0), Sense::click());
                    let p = ui.painter();
                    let chosen = t.id == current;
                    let border = if chosen { Stroke::new(2.0, orange()) } else { Stroke::new(1.0, bg3()) };
                    p.rect(rect, 8.0, t.pal.bg0, border, egui::StrokeKind::Inside);
                    p.text(rect.min + vec2(12.0, 18.0), Align2::LEFT_CENTER, &t.name, FontId::proportional(13.5), t.pal.fg1);
                    for (k, color) in [t.pal.orange, t.pal.yellow, t.pal.green, t.pal.blue, t.pal.purple].into_iter().enumerate() {
                        p.circle_filled(rect.left_bottom() + vec2(17.0 + k as f32 * 16.0, -18.0), 5.0, color);
                    }
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        acts.push(Act::SetTheme(i));
                    }
                }
            });
        });
    }
}
