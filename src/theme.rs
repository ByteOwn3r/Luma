//! gruvbox-dark theme + fonts (Inter) with an Obsidian look.

use eframe::egui::{
    self, epaint::Shadow, style::ScrollStyle, Color32, CornerRadius, FontData, FontDefinitions,
    FontFamily, FontId, Stroke, TextStyle, Theme, ThemePreference, Visuals,
};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

// --- Palettes -----------------------------------------------------------------
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg0_h: Color32,
    pub bg0: Color32,
    pub bg1: Color32,
    pub bg2: Color32,
    pub bg3: Color32,
    pub bg4: Color32,
    pub fg0: Color32,
    pub fg1: Color32,
    pub fg2: Color32,
    pub fg3: Color32,
    pub fg4: Color32,
    pub gray: Color32,
    pub red: Color32,
    pub green: Color32,
    pub yellow: Color32,
    pub blue: Color32,
    pub purple: Color32,
    pub aqua: Color32,
    pub orange: Color32,
}

struct Builtin {
    id: &'static str,
    name: &'static str,
    dark: bool,
    pal: Palette,
}

#[derive(Clone)]
pub struct ThemeDef {
    pub id: String,
    pub name: String,
    pub dark: bool,
    pub pal: Palette,
    pub custom: bool,
}

const fn c(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

const fn builtin(p: &crate::palettes::BuiltinPalette) -> Builtin {
    Builtin {
        id: p.id, name: p.name, dark: p.dark,
        pal: Palette {
            bg0_h: c(p.colors[0]),
            bg0: c(p.colors[1]),
            bg1: c(p.colors[2]),
            bg2: c(p.colors[3]),
            bg3: c(p.colors[4]),
            bg4: c(p.colors[5]),
            fg0: c(p.colors[6]),
            fg1: c(p.colors[7]),
            fg2: c(p.colors[8]),
            fg3: c(p.colors[9]),
            fg4: c(p.colors[10]),
            gray: c(p.colors[11]),
            red: c(p.colors[12]),
            green: c(p.colors[13]),
            yellow: c(p.colors[14]),
            blue: c(p.colors[15]),
            purple: c(p.colors[16]),
            aqua: c(p.colors[17]),
            orange: c(p.colors[18]),
        },
    }
}

const BUILTIN: &[Builtin] = &[
    builtin(&crate::palettes::BUILTINS[0]),
    builtin(&crate::palettes::BUILTINS[1]),
    builtin(&crate::palettes::BUILTINS[2]),
    builtin(&crate::palettes::BUILTINS[3]),
    builtin(&crate::palettes::BUILTINS[4]),
    builtin(&crate::palettes::BUILTINS[5]),
    builtin(&crate::palettes::BUILTINS[6]),
    builtin(&crate::palettes::BUILTINS[7]),
    builtin(&crate::palettes::BUILTINS[8]),
];

static ACTIVE: RwLock<(String, Palette)> = RwLock::new((String::new(), BUILTIN[0].pal));

fn pal() -> Palette {
    ACTIVE.read().unwrap().1
}

/// Id of the applied theme.
pub fn current_id() -> String {
    ACTIVE.read().unwrap().0.clone()
}

fn custom_file() -> Option<PathBuf> {
    crate::paths::data_dir().map(|d| d.join("themes.txt"))
}

fn hex(c: Color32) -> String {
    format!("{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

fn to_line(t: &ThemeDef) -> String {
    let p = &t.pal;
    let cols = [p.bg0_h, p.bg0, p.bg1, p.bg2, p.bg3, p.bg4, p.fg0, p.fg1, p.fg2, p.fg3, p.fg4, p.gray, p.red, p.green, p.yellow, p.blue, p.purple, p.aqua, p.orange];
    let cols: Vec<String> = cols.iter().map(|&c| hex(c)).collect();
    format!("{}\t{}\t{}\t{}", t.id, t.name, t.dark as u8, cols.join(" "))
}

fn from_line(l: &str) -> Option<ThemeDef> {
    let f: Vec<&str> = l.split('\t').collect();
    if f.len() != 4 {
        return None;
    }
    let v: Vec<Color32> = f[3].split(' ').filter_map(|h| u32::from_str_radix(h, 16).ok()).map(c).collect();
    if v.len() != 19 {
        return None;
    }
    let pal = Palette { bg0_h: v[0], bg0: v[1], bg1: v[2], bg2: v[3], bg3: v[4], bg4: v[5], fg0: v[6], fg1: v[7], fg2: v[8], fg3: v[9], fg4: v[10], gray: v[11], red: v[12], green: v[13], yellow: v[14], blue: v[15], purple: v[16], aqua: v[17], orange: v[18] };
    Some(ThemeDef { id: f[0].into(), name: f[1].into(), dark: f[2] == "1", pal, custom: true })
}

/// Built-in themes plus the ones you created.
pub fn load_all() -> Vec<ThemeDef> {
    let mut list: Vec<ThemeDef> = BUILTIN
        .iter()
        .map(|b| ThemeDef { id: b.id.into(), name: b.name.into(), dark: b.dark, pal: b.pal, custom: false })
        .collect();
    if let Some(t) = custom_file().and_then(|f| std::fs::read_to_string(f).ok()) {
        list.extend(t.lines().filter_map(from_line));
    }
    list
}

pub fn save_custom(list: &[ThemeDef]) {
    let Some(f) = custom_file() else { return };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let text: String = list.iter().filter(|t| t.custom).map(|t| to_line(t) + "\n").collect();
    let _ = std::fs::write(f, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_theme_roundtrip() {
        for mut t in load_all() {
            t.custom = true;
            let back = from_line(&to_line(&t)).unwrap();
            assert_eq!(to_line(&back), to_line(&t));
        }
    }
}

pub fn bg0_h() -> Color32 {
    pal().bg0_h
}
pub fn bg0() -> Color32 {
    pal().bg0
}
pub fn bg1() -> Color32 {
    pal().bg1
}
pub fn bg2() -> Color32 {
    pal().bg2
}
pub fn bg3() -> Color32 {
    pal().bg3
}
pub fn bg4() -> Color32 {
    pal().bg4
}
pub fn fg0() -> Color32 {
    pal().fg0
}
pub fn fg1() -> Color32 {
    pal().fg1
}
pub fn fg2() -> Color32 {
    pal().fg2
}
pub fn fg3() -> Color32 {
    pal().fg3
}
pub fn fg4() -> Color32 {
    pal().fg4
}
pub fn gray() -> Color32 {
    pal().gray
}
pub fn red() -> Color32 {
    pal().red
}
pub fn green() -> Color32 {
    pal().green
}
pub fn yellow() -> Color32 {
    pal().yellow
}
pub fn blue() -> Color32 {
    pal().blue
}
pub fn purple() -> Color32 {
    pal().purple
}
pub fn aqua() -> Color32 {
    pal().aqua
}
pub fn orange() -> Color32 {
    pal().orange
}

/// Colour of each heading level (H1..H6). Change to taste.
pub fn heading_color(level: usize) -> Color32 {
    match level {
        1 => orange(),
        2 => yellow(),
        3 => green(),
        4 => aqua(),
        5 => blue(),
        _ => purple(),
    }
}

/// Size of each heading level, 16 px base (Obsidian proportions).
pub fn heading_size(level: usize) -> f32 {
    match level {
        1 => 29.0,
        2 => 25.0,
        3 => 21.5,
        4 => 19.0,
        5 => 17.0,
        _ => 16.0,
    }
}

pub const BODY: f32 = 16.0;
pub const MONO: f32 = 14.5;
pub const LINE: f32 = 1.65;

pub fn bold() -> FontFamily {
    FontFamily::Name("inter-bold".into())
}
pub fn italic() -> FontFamily {
    FontFamily::Name("inter-italic".into())
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add("inter", include_bytes!("../assets/Inter-Regular.ttf"));
    add("inter-bold", include_bytes!("../assets/Inter-Bold.ttf"));
    add("inter-italic", include_bytes!("../assets/Inter-Italic.ttf"));

    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let with_fallback = |first: &str| {
        let mut v = vec![first.to_owned()];
        v.extend(fallback.iter().cloned());
        v
    };
    let bold_fam = with_fallback("inter-bold");
    let italic_fam = with_fallback("inter-italic");
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "inter".to_owned());
    fonts.families.insert(bold(), bold_fam);
    fonts.families.insert(italic(), italic_fam);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, theme: &ThemeDef) {
    install_fonts(ctx);
    set_theme(ctx, theme);
}

/// Switches theme on the fly (also used by the theme editor preview).
pub fn set_theme(ctx: &egui::Context, theme: &ThemeDef) {
    *ACTIVE.write().unwrap() = (theme.id.clone(), theme.pal);
    ctx.set_theme(ThemePreference::Dark);

    let dark = theme.dark;
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = bg0();
    v.window_fill = bg0();
    v.extreme_bg_color = bg0_h();
    v.faint_bg_color = bg1();
    v.code_bg_color = bg1();
    v.hyperlink_color = blue();
    v.warn_fg_color = orange();
    v.error_fg_color = red();
    v.window_stroke = Stroke::new(1.0, bg2());
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_shadow = Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    v.selection.bg_fill = blue().gamma_multiply(if dark { 0.45 } else { 0.3 });
    v.selection.stroke = Stroke::new(1.0, yellow());
    v.text_cursor.stroke = Stroke::new(2.0, fg0());

    let r = CornerRadius::same(5);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = bg0();
    w.noninteractive.weak_bg_fill = bg0();
    w.noninteractive.bg_stroke = Stroke::new(1.0, bg1());
    w.noninteractive.fg_stroke = Stroke::new(1.0, fg1());
    w.noninteractive.corner_radius = r;
    w.inactive.bg_fill = bg1();
    w.inactive.weak_bg_fill = bg1();
    w.inactive.bg_stroke = Stroke::NONE;
    w.inactive.fg_stroke = Stroke::new(1.0, fg2());
    w.inactive.corner_radius = r;
    w.hovered.bg_fill = bg2();
    w.hovered.weak_bg_fill = bg2();
    w.hovered.bg_stroke = Stroke::NONE;
    w.hovered.fg_stroke = Stroke::new(1.0, fg0());
    w.hovered.corner_radius = r;
    w.active.bg_fill = bg3();
    w.active.weak_bg_fill = bg3();
    w.active.bg_stroke = Stroke::NONE;
    w.active.fg_stroke = Stroke::new(1.0, fg0());
    w.active.corner_radius = r;
    w.open.bg_fill = bg2();
    w.open.weak_bg_fill = bg2();
    w.open.corner_radius = r;

    ctx.style_mut_of(Theme::Dark, |style| {
        style.visuals = v;
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.menu_margin = egui::Margin::same(6);
        style.spacing.scroll = ScrollStyle::floating();
        style.interaction.selectable_labels = false;
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(11.5)),
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(14.0)),
            (TextStyle::Heading, FontId::new(22.0, bold())),
            (TextStyle::Monospace, FontId::monospace(13.5)),
        ]
        .into();
    });
}
