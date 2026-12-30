//! Interface translations. The Spanish text is the key: `assets/lang/es.txt` lists every key and
//! each other file has its translation on the same line.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::RwLock;

/// (code, name in its own language, translations)
pub const LANGUAGES: &[(&str, &str, &str)] = &[
    ("es", "Español", include_str!("../assets/lang/es.txt")),
    ("en", "English", include_str!("../assets/lang/en.txt")),
    ("ca", "Català", include_str!("../assets/lang/ca.txt")),
    ("eu", "Euskara", include_str!("../assets/lang/eu.txt")),
    ("gl", "Galego", include_str!("../assets/lang/gl.txt")),
    ("fr", "Français", include_str!("../assets/lang/fr.txt")),
    ("de", "Deutsch", include_str!("../assets/lang/de.txt")),
    ("it", "Italiano", include_str!("../assets/lang/it.txt")),
    ("pt", "Português", include_str!("../assets/lang/pt.txt")),
    ("nl", "Nederlands", include_str!("../assets/lang/nl.txt")),
    ("pl", "Polski", include_str!("../assets/lang/pl.txt")),
    ("sv", "Svenska", include_str!("../assets/lang/sv.txt")),
    ("tr", "Türkçe", include_str!("../assets/lang/tr.txt")),
    ("ru", "Русский", include_str!("../assets/lang/ru.txt")),
    ("uk", "Українська", include_str!("../assets/lang/uk.txt")),
];

type Table = HashMap<&'static str, &'static str>;
static ACTIVE: RwLock<Option<(&'static str, Table)>> = RwLock::new(None);

/// Switches language; unknown codes mean Spanish.
pub fn set(code: &str) {
    let (code, _, text) = LANGUAGES.iter().find(|l| l.0 == code).unwrap_or(&LANGUAGES[0]);
    let table = LANGUAGES[0].2.lines().zip(text.lines()).collect();
    *ACTIVE.write().unwrap() = Some((code, table));
}

pub fn current() -> &'static str {
    ACTIVE.read().unwrap().as_ref().map_or("es", |a| a.0)
}

pub fn tr(key: &'static str) -> &'static str {
    ACTIVE.read().unwrap().as_ref().and_then(|a| a.1.get(key).copied()).unwrap_or(key)
}

/// `tr` with each `{}` replaced by the next argument.
pub fn trf(key: &'static str, args: &[&dyn Display]) -> String {
    let mut parts = tr(key).split("{}");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for (i, part) in parts.enumerate() {
        if let Some(a) = args.get(i) {
            out.push_str(&a.to_string());
        }
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_complete() {
        let keys: Vec<&str> = LANGUAGES[0].2.lines().collect();
        for (code, _, text) in LANGUAGES {
            let lines: Vec<&str> = text.lines().collect();
            assert_eq!(lines.len(), keys.len(), "{code}");
            for (k, t) in keys.iter().zip(lines) {
                assert!(!t.is_empty(), "{code}: {k}");
                assert_eq!(k.matches("{}").count(), t.matches("{}").count(), "{code}: {k}");
            }
        }
    }
}
