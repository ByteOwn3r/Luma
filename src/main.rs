// On Windows, do not open a console next to the window (release).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod i18n;
mod icon;
mod icons;
mod marks;
mod md_highlight;
mod md_render;
mod paths;
mod state;
mod sync;
mod theme;
mod vault;
mod vaults;
mod background;

use eframe::egui;
pub use notes::{editing, fuzzy, palettes};

fn main() -> eframe::Result {
    // Headless mode: the app launches it on close to push the changes.
    if background::run_if_requested() {
        return Ok(());
    }
    let started = std::time::Instant::now();
    let (w, h) = state::State::load().win.unwrap_or((1180.0, 760.0));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([w.max(560.0), h.max(360.0)])
            .with_min_inner_size([560.0, 360.0])
            .with_title("Notas")
            .with_app_id("notes")
            .with_icon(icon::app_icon(256, icon::MARGIN)),
        ..Default::default()
    };
    eframe::run_native(
        "Notas",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, started)))),
    )
}
