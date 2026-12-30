//! Icons and colours of notes and folders. Saved inside the vault (`.notes/marks.txt`) so they
//! travel with git; your own SVG files go in `.notes/icons/`.

use eframe::egui::{Color32, ColorImage};
use resvg::{tiny_skia, usvg};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const BUILTIN: &[(&str, &str)] = &[
    ("file", include_str!("../assets/icons/file.svg")),
    ("file-text", include_str!("../assets/icons/file-text.svg")),
    ("folder", include_str!("../assets/icons/folder.svg")),
    ("book", include_str!("../assets/icons/book.svg")),
    ("bookmark", include_str!("../assets/icons/bookmark.svg")),
    ("star", include_str!("../assets/icons/star.svg")),
    ("heart", include_str!("../assets/icons/heart.svg")),
    ("flag", include_str!("../assets/icons/flag.svg")),
    ("tag", include_str!("../assets/icons/tag.svg")),
    ("check", include_str!("../assets/icons/check.svg")),
    ("calendar", include_str!("../assets/icons/calendar.svg")),
    ("clock", include_str!("../assets/icons/clock.svg")),
    ("code", include_str!("../assets/icons/code.svg")),
    ("terminal", include_str!("../assets/icons/terminal.svg")),
    ("lock", include_str!("../assets/icons/lock.svg")),
    ("shield", include_str!("../assets/icons/shield.svg")),
    ("network", include_str!("../assets/icons/network.svg")),
    ("server", include_str!("../assets/icons/server.svg")),
    ("database", include_str!("../assets/icons/database.svg")),
    ("bug", include_str!("../assets/icons/bug.svg")),
    ("bulb", include_str!("../assets/icons/bulb.svg")),
    ("rocket", include_str!("../assets/icons/rocket.svg")),
    ("home", include_str!("../assets/icons/home.svg")),
    ("user", include_str!("../assets/icons/user.svg")),
    ("briefcase", include_str!("../assets/icons/briefcase.svg")),
    ("graduation", include_str!("../assets/icons/graduation.svg")),
    ("music", include_str!("../assets/icons/music.svg")),
    ("image", include_str!("../assets/icons/image.svg")),
    ("globe", include_str!("../assets/icons/globe.svg")),
    ("pin", include_str!("../assets/icons/pin.svg")),
    ("zap", include_str!("../assets/icons/zap.svg")),
];

/// Internal name of the "back to the theme colour" button.
pub const RESET: &str = "ui:reset";

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Mark {
    /// Icon name; empty = no icon.
    pub icon: String,
    /// `None` = the theme's colour.
    pub color: Option<Color32>,
}

impl Mark {
    pub fn is_empty(&self) -> bool {
        self.icon.is_empty() && self.color.is_none()
    }
}

pub fn color_to_hex(c: Color32) -> String {
    format!("{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

pub fn color_from_hex(s: &str) -> Option<Color32> {
    let v = u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)?;
    Some(Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// Keyed by path relative to the vault, with `/`.
#[derive(Default)]
pub struct Marks {
    root: PathBuf,
    map: BTreeMap<String, Mark>,
}

/// Is `key` this path or something inside it?
fn within(key: &str, path: &str) -> bool {
    key.strip_prefix(path).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

impl Marks {
    pub fn load(root: &Path) -> Marks {
        let text = std::fs::read_to_string(root.join(".notes/marks.txt")).unwrap_or_default();
        let map = text
            .lines()
            .filter_map(|l| {
                let mut f = l.split('\t');
                let (path, icon, color) = (f.next()?, f.next()?, f.next()?);
                Some((path.to_owned(), Mark { icon: icon.to_owned(), color: color_from_hex(color) }))
            })
            .collect();
        Marks { root: root.to_path_buf(), map }
    }

    fn save(&self) {
        let dir = self.root.join(".notes");
        if self.map.is_empty() && !dir.join("marks.txt").exists() {
            return;
        }
        let _ = std::fs::create_dir_all(&dir);
        let text: String = self
            .map
            .iter()
            .map(|(p, m)| format!("{p}\t{}\t{}\n", m.icon, m.color.map_or("-".into(), color_to_hex)))
            .collect();
        let _ = std::fs::write(dir.join("marks.txt"), text);
    }

    pub fn get(&self, path: &str) -> Option<&Mark> {
        self.map.get(path)
    }

    pub fn set(&mut self, path: &str, mark: Mark) {
        if mark.is_empty() {
            self.map.remove(path);
        } else {
            self.map.insert(path.to_owned(), mark);
        }
        self.save();
    }

    /// Follows a rename or move, including everything inside a folder.
    pub fn rename(&mut self, old: &str, new: &str) {
        let moved: Vec<String> = self.map.keys().filter(|k| within(k, old)).cloned().collect();
        for key in &moved {
            if let Some(m) = self.map.remove(key) {
                self.map.insert(format!("{new}{}", &key[old.len()..]), m);
            }
        }
        if !moved.is_empty() {
            self.save();
        }
    }

    pub fn remove(&mut self, path: &str) {
        let before = self.map.len();
        self.map.retain(|k, _| !within(k, path));
        if before != self.map.len() {
            self.save();
        }
    }

    pub fn is_custom(name: &str) -> bool {
        !BUILTIN.iter().any(|i| i.0 == name)
    }

    /// Copies a file into the vault's icons if it really is an SVG. Returns its icon name.
    pub fn import(&self, file: &Path) -> Option<String> {
        let is_svg = file.extension().is_some_and(|x| x.eq_ignore_ascii_case("svg"));
        if !is_svg || file.metadata().map_or(true, |m| m.len() >= 200_000) {
            return None;
        }
        let svg = std::fs::read_to_string(file).ok()?;
        rasterize(&svg, 16)?;
        let stem: String = file.file_stem()?.to_string_lossy().chars().filter(|c| !"\t:".contains(*c)).collect();
        let dir = self.root.join(".notes/icons");
        std::fs::create_dir_all(&dir).ok()?;
        // never shadow a built-in icon or overwrite another file
        let mut name = stem.clone();
        let mut n = 2;
        while !Marks::is_custom(&name) || dir.join(format!("{name}.svg")).exists() {
            name = format!("{stem} {n}");
            n += 1;
        }
        std::fs::write(dir.join(format!("{name}.svg")), svg).ok()?;
        Some(name)
    }

    pub fn delete_icon(&self, name: &str) -> std::io::Result<()> {
        std::fs::remove_file(self.root.join(".notes/icons").join(format!("{name}.svg")))
    }

    /// Built-in names followed by the vault's own SVG files.
    pub fn icon_names(&self) -> Vec<String> {
        let mut names: Vec<String> = BUILTIN.iter().map(|i| i.0.to_owned()).collect();
        if let Ok(dir) = std::fs::read_dir(self.root.join(".notes/icons")) {
            let mut own: Vec<String> = dir
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("svg")))
                .filter_map(|p| Some(p.file_stem()?.to_string_lossy().into_owned()))
                .filter(|n| !names.contains(n))
                .collect();
            own.sort();
            names.extend(own);
        }
        names
    }

    pub fn icon_source(&self, name: &str) -> Option<String> {
        if name == RESET {
            return Some(include_str!("../assets/ui/reset.svg").to_owned());
        }
        if let Some((_, svg)) = BUILTIN.iter().find(|i| i.0 == name) {
            return Some((*svg).to_owned());
        }
        let file = self.root.join(".notes/icons").join(format!("{name}.svg"));
        let small = file.metadata().is_ok_and(|m| m.len() < 200_000);
        small.then(|| std::fs::read_to_string(file).ok()).flatten()
    }
}

/// Renders an SVG as a white mask, so it can be tinted with any colour.
pub fn rasterize(svg: &str, size: u32) -> Option<ColorImage> {
    // An icon must not pull in other files from disk.
    let resolvers = usvg::Resolvers {
        image_href: usvg::ImageHrefResolver { resolve_string: Box::new(|_, _, _| None), ..Default::default() },
    };
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size)?;
    let s = size as f32 / tree.size().width().max(tree.size().height());
    let (dx, dy) = ((size as f32 - tree.size().width() * s) / 2.0, (size as f32 - tree.size().height() * s) / 2.0);
    resvg::render(&tree, tiny_skia::Transform::from_scale(s, s).post_translate(dx, dy), &mut pixmap.as_mut());
    let pixels = pixmap.pixels().iter().map(|p| Color32::from_white_alpha(p.alpha())).collect();
    Some(ColorImage::new([size as usize; 2], pixels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_icon_renders() {
        for (name, svg) in BUILTIN {
            let img = rasterize(svg, 48).unwrap_or_else(|| panic!("{name}"));
            assert!(img.pixels.iter().any(|p| p.a() > 200), "{name} is blank");
        }
    }

    #[test]
    fn only_real_svg_files_are_imported() {
        let root = std::env::temp_dir().join(format!("notes-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("star.svg"), BUILTIN[0].1).unwrap();
        std::fs::write(root.join("fake.svg"), "not an image").unwrap();
        std::fs::write(root.join("photo.png"), BUILTIN[0].1).unwrap();
        let marks = Marks::load(&root);
        assert_eq!(marks.import(&root.join("star.svg")).as_deref(), Some("star 2"));
        assert!(marks.import(&root.join("fake.svg")).is_none());
        assert!(marks.import(&root.join("photo.png")).is_none());
        assert!(marks.icon_names().contains(&"star 2".to_owned()));
        marks.delete_icon("star 2").unwrap();
        assert!(!marks.icon_names().contains(&"star 2".to_owned()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn marks_persist_and_follow_moves() {
        let root = std::env::temp_dir().join(format!("notes-marks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let mut m = Marks::load(&root);
        let star = Mark { icon: "star".into(), color: color_from_hex("ff8000") };
        m.set("Class/a.md", star.clone());
        m.set("Classroom.md", star.clone());
        m.rename("Class", "School");
        let back = Marks::load(&root);
        assert_eq!(back.get("School/a.md"), Some(&star));
        assert!(back.get("Classroom.md").is_some(), "a similar name is not inside the folder");
        let mut back = back;
        back.remove("School");
        assert!(back.get("School/a.md").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }
}
