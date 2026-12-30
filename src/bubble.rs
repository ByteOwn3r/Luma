//! Speech-bubble popovers, context menu rows and a small colour picker.

use super::*;
use eframe::egui::{epaint, Vec2};

/// A popover pointing at `anchor` (or centred if there is none). Returns true on a click outside.
pub(super) fn bubble(ctx: &Context, id: &str, anchor: Option<egui::Pos2>, add: impl FnOnce(&mut Ui)) -> bool {
    let popup_open = egui::Popup::is_any_open(ctx);
    let screen = ctx.content_rect();
    let at = anchor.unwrap_or_else(|| pos2(screen.center().x - 180.0, screen.top() + 120.0));
    let shadow = ctx.style().visuals.window_shadow;
    let area = egui::Area::new(Id::new(id))
        .order(Order::Foreground)
        .fixed_pos(pos2(at.x + 14.0, at.y - 30.0))
        .constrain(true)
        .show(ctx, |ui| {
            Frame::new()
                .fill(bg0())
                .stroke(Stroke::new(1.0, bg3()))
                .corner_radius(12.0)
                .inner_margin(Margin::same(14))
                .shadow(shadow)
                .show(ui, add);
        });
    let rect = area.response.rect;
    if anchor.is_some() && rect.left() > at.x {
        // the tail overlaps the border by 1px so they read as one shape
        let y = at.y.clamp(rect.top() + 18.0, rect.bottom() - 18.0);
        let tip = pos2(rect.left() - 10.0, y);
        let (top, bottom) = (pos2(rect.left() + 1.5, y - 10.0), pos2(rect.left() + 1.5, y + 10.0));
        let painter = ctx.layer_painter(area.response.layer_id);
        painter.add(epaint::Shape::convex_polygon(vec![tip, top, bottom], bg0(), Stroke::NONE));
        painter.line_segment([tip, pos2(rect.left(), y - 9.0)], Stroke::new(1.0, bg3()));
        painter.line_segment([tip, pos2(rect.left(), y + 9.0)], Stroke::new(1.0, bg3()));
    }
    !popup_open
        && ctx.input(|i| i.pointer.primary_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p)))
}

/// Context menu row: icon, label and hover highlight.
pub(super) fn menu_item(ui: &mut Ui, icon: Icon, label: &str, danger: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(200.0), 30.0), Sense::click());
    let color = if danger { red() } else { fg1() };
    if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, if danger { red().gamma_multiply(0.18) } else { bg1() });
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let at = Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(15.0, 15.0));
    icons::paint(ui.painter(), at, icon, if danger { red() } else { fg3() });
    ui.painter().text(pos2(rect.left() + 34.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.5), color);
    resp.clicked()
}

/// Round colour swatch that opens a picker. Returns true when the colour changes.
pub(super) fn color_circle(ui: &mut Ui, color: &mut Color32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    ui.painter().circle(rect.center(), 10.0, *color, Stroke::new(if resp.hovered() { 2.0 } else { 1.0 }, fg4()));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let mut changed = false;
    egui::Popup::from_toggle_button_response(&resp)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| changed = picker(ui, resp.id, color));
    changed
}

/// Saturation/value square plus hue bar; no text, so nothing to translate.
fn picker(ui: &mut Ui, id: Id, color: &mut Color32) -> bool {
    use egui::ecolor::Hsva;
    // keep the HSV values between frames: greys would otherwise lose their hue
    let stored: Option<(Color32, Hsva)> = ui.data(|d| d.get_temp(id));
    let mut hsva = stored.filter(|s| s.0 == *color).map_or_else(|| Hsva::from(*color), |s| s.1);
    let before = hsva;

    let size = vec2(200.0, 130.0);
    let (sv, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    if let Some(p) = resp.interact_pointer_pos() {
        hsva.s = ((p.x - sv.left()) / size.x).clamp(0.0, 1.0);
        hsva.v = (1.0 - (p.y - sv.top()) / size.y).clamp(0.0, 1.0);
    }
    gradient(ui, sv, 12, 12, |x, y| Hsva::new(hsva.h, x, 1.0 - y, 1.0).into());
    let mark = pos2(sv.left() + hsva.s * size.x, sv.bottom() - hsva.v * size.y);
    ui.painter().circle_stroke(mark, 5.0, Stroke::new(2.0, if hsva.v > 0.6 { Color32::BLACK } else { Color32::WHITE }));

    ui.add_space(4.0);
    let (bar, resp) = ui.allocate_exact_size(vec2(size.x, 14.0), Sense::click_and_drag());
    if let Some(p) = resp.interact_pointer_pos() {
        hsva.h = ((p.x - bar.left()) / size.x).clamp(0.0, 0.999);
    }
    gradient(ui, bar, 24, 1, |x, _| Hsva::new(x, 0.85, 0.95, 1.0).into());
    ui.painter().circle_stroke(pos2(bar.left() + hsva.h * size.x, bar.center().y), 6.0, Stroke::new(2.0, Color32::WHITE));

    let changed = hsva != before;
    if changed {
        *color = hsva.into();
    }
    ui.data_mut(|d| d.insert_temp(id, (*color, hsva)));
    changed
}

fn gradient(ui: &Ui, rect: Rect, nx: u32, ny: u32, at: impl Fn(f32, f32) -> Color32) {
    let mut mesh = epaint::Mesh::default();
    for j in 0..=ny {
        for i in 0..=nx {
            let t = Vec2::new(i as f32 / nx as f32, j as f32 / ny as f32);
            mesh.colored_vertex(rect.min + rect.size() * t, at(t.x, t.y));
        }
    }
    for j in 0..ny {
        for i in 0..nx {
            let a = j * (nx + 1) + i;
            mesh.add_triangle(a, a + 1, a + nx + 1);
            mesh.add_triangle(a + 1, a + nx + 2, a + nx + 1);
        }
    }
    ui.painter().add(mesh);
}
