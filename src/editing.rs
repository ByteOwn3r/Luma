//! Obsidian-like editing: continue lists with Enter, indent with Tab,
//! bold/italic shortcuts. Everything works on *character* indices (what egui uses).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Bullet,
    Ordered,
    Quote,
}

#[derive(Clone, Copy, Debug)]
pub struct Prefix {
    pub kind: Kind,
    pub indent_end: usize,
    pub marker_end: usize,
    /// (start, end, done) of the `[ ]` / `[x]` box.
    pub task: Option<(usize, usize, bool)>,
    /// Total prefix length in bytes (spaces and box included).
    pub total: usize,
}

pub fn parse_prefix(line: &str) -> Option<Prefix> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let indent_end = i;
    if i < b.len() && b[i] == b'>' {
        while i < b.len() && (b[i] == b'>' || b[i] == b' ') {
            i += 1;
        }
        return Some(Prefix { kind: Kind::Quote, indent_end, marker_end: i, task: None, total: i });
    }
    let (kind, marker_end) = if i < b.len() && matches!(b[i], b'-' | b'*' | b'+') {
        (Kind::Bullet, i + 1)
    } else {
        let digits = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        if (1..=9).contains(&digits) && matches!(b.get(i + digits), Some(b'.') | Some(b')')) {
            (Kind::Ordered, i + digits + 1)
        } else {
            return None;
        }
    };
    if !matches!(b.get(marker_end), Some(b' ') | Some(b'\t')) {
        return None;
    }
    let mut j = marker_end;
    while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
        j += 1;
    }
    let mut task = None;
    let mut total = j;
    if j + 3 < b.len() + 1
        && b.get(j) == Some(&b'[')
        && matches!(b.get(j + 1), Some(b' ') | Some(b'x') | Some(b'X'))
        && b.get(j + 2) == Some(&b']')
        && matches!(b.get(j + 3), Some(b' ') | None)
    {
        task = Some((j, j + 3, b[j + 1] != b' '));
        total = if b.get(j + 3).is_some() { j + 4 } else { j + 3 };
    }
    Some(Prefix { kind, indent_end, marker_end, task, total })
}

pub fn byte_of_char(s: &str, c: usize) -> usize {
    s.char_indices().nth(c).map(|(b, _)| b).unwrap_or(s.len())
}

pub fn char_of_byte(s: &str, b: usize) -> usize {
    s[..b.min(s.len())].chars().count()
}

fn line_bounds(s: &str, byte: usize) -> (usize, usize) {
    let start = s[..byte].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = s[byte..].find('\n').map(|i| byte + i).unwrap_or(s.len());
    (start, end)
}

/// Replaces the character range `[from, to)` with `with` and leaves the selection at `sel`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub from: usize,
    pub to: usize,
    pub with: String,
    pub sel: (usize, usize),
}

pub fn apply(text: &mut String, e: &Edit) {
    let bf = byte_of_char(text, e.from);
    let bt = byte_of_char(text, e.to);
    text.replace_range(bf..bt, &e.with);
}

fn plain(from: usize, to: usize, with: &str) -> Edit {
    let cursor = from + with.chars().count();
    Edit { from, to, with: with.to_owned(), sel: (cursor, cursor) }
}

/// Enter: continues lists, tasks and quotes; on an empty item it removes the marker.
pub fn on_enter(text: &str, from: usize, to: usize) -> Edit {
    if from != to {
        return plain(from, to, "\n");
    }
    let cb = byte_of_char(text, from);
    let (ls, le) = line_bounds(text, cb);
    let line = &text[ls..le];
    let Some(p) = parse_prefix(line) else {
        // no list: keep the current line's indentation
        let indent: String = line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        let keep = if cb - ls >= indent.len() { indent } else { String::new() };
        return plain(from, to, &format!("\n{keep}"));
    };
    if cb - ls < p.total.min(line.len()) && cb != le {
        return plain(from, to, "\n"); // the cursor is inside the marker
    }
    if line[p.total.min(line.len())..].trim().is_empty() && cb == le {
        let (cf, ct) = (char_of_byte(text, ls), char_of_byte(text, le));
        return Edit { from: cf, to: ct, with: String::new(), sel: (cf, cf) };
    }
    let indent = &line[..p.indent_end];
    let marker = &line[p.indent_end..p.marker_end];
    let next = match p.kind {
        Kind::Quote => format!("{indent}{} ", marker.trim_end()),
        Kind::Bullet => format!("{indent}{marker} {}", if p.task.is_some() { "[ ] " } else { "" }),
        Kind::Ordered => {
            let digits: String = marker.chars().take_while(|c| c.is_ascii_digit()).collect();
            let delim = marker.chars().last().unwrap_or('.');
            let n: u64 = digits.parse().unwrap_or(0) + 1;
            format!("{indent}{n}{delim} {}", if p.task.is_some() { "[ ] " } else { "" })
        }
    };
    plain(from, to, &format!("\n{next}"))
}

/// Tab / Shift+Tab on a list item: indents or outdents. `None` = default behaviour.
pub fn on_tab(text: &str, from: usize, to: usize, shift: bool) -> Option<Edit> {
    let cb = byte_of_char(text, from);
    let (ls, le) = line_bounds(text, cb);
    let line = &text[ls..le];
    let p = parse_prefix(line)?;
    if p.kind == Kind::Quote {
        return None;
    }
    let cs = char_of_byte(text, ls);
    if !shift {
        return Some(Edit { from: cs, to: cs, with: "\t".into(), sel: (from + 1, to + 1) });
    }
    let remove = if line.starts_with('\t') {
        1
    } else {
        line.bytes().take(4).take_while(|b| *b == b' ').count()
    };
    if remove == 0 {
        return Some(Edit { from, to, with: text.chars().skip(from).take(to - from).collect(), sel: (from, to) });
    }
    Some(Edit {
        from: cs,
        to: cs + remove,
        with: String::new(),
        sel: (from.saturating_sub(remove).max(cs), to.saturating_sub(remove).max(cs)),
    })
}

/// Wraps the selection with `marker` (`**`, `*`...). Without selection, inserts the pair and leaves the cursor inside.
pub fn wrap_selection(text: &str, from: usize, to: usize, marker: &str) -> Edit {
    let m = marker.chars().count();
    if from == to {
        return Edit { from, to, with: format!("{marker}{marker}"), sel: (from + m, from + m) };
    }
    let selected: String = text.chars().skip(from).take(to - from).collect();
    let already = selected.starts_with(marker) && selected.ends_with(marker) && selected.chars().count() >= 2 * m;
    if already {
        let inner: String = selected.chars().skip(m).take(selected.chars().count() - 2 * m).collect();
        let n = inner.chars().count();
        return Edit { from, to, with: inner, sel: (from, from + n) };
    }
    Edit { from, to, with: format!("{marker}{selected}{marker}"), sel: (from + m, to + m) }
}

/// If the cursor (character index) is inside `[[link]]`, returns its target.
pub fn wikilink_at(text: &str, char_idx: usize) -> Option<String> {
    let b = byte_of_char(text, char_idx);
    let (ls, le) = line_bounds(text, b);
    let line = &text[ls..le];
    let rel = b - ls;
    let mut search = 0;
    while let Some(open) = line[search..].find("[[") {
        let open = search + open;
        let close = line[open + 2..].find("]]")? + open + 2;
        if rel >= open && rel <= close + 2 {
            let inner = &line[open + 2..close];
            return Some(inner.to_owned());
        }
        search = close + 2;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, cursor: usize) -> (String, usize) {
        let e = on_enter(text, cursor, cursor);
        let mut t = text.to_owned();
        apply(&mut t, &e);
        (t, e.sel.0)
    }

    #[test]
    fn continues_bullets_and_tasks() {
        assert_eq!(run("- uno", 5), ("- uno\n- ".into(), 8));
        assert_eq!(run("- [x] hecho", 11), ("- [x] hecho\n- [ ] ".into(), 18));
        assert_eq!(run("3. tres", 7), ("3. tres\n4. ".into(), 11));
        assert_eq!(run("> cita", 6), ("> cita\n> ".into(), 9));
    }

    #[test]
    fn empty_item_clears_marker() {
        assert_eq!(run("- uno\n- ", 8), ("- uno\n".into(), 6));
    }

    #[test]
    fn plain_enter_keeps_indent_and_unicode() {
        assert_eq!(run("  texto ñandú", 13), ("  texto ñandú\n  ".into(), 16));
        assert_eq!(run("ñu", 1), ("ñ\nu".into(), 2));
    }

    #[test]
    fn tab_indents_lists_only() {
        let e = on_tab("- a", 3, 3, false).unwrap();
        let mut t = "- a".to_owned();
        apply(&mut t, &e);
        assert_eq!(t, "\t- a");
        assert!(on_tab("texto", 2, 2, false).is_none());
        let e = on_tab("\t- a", 4, 4, true).unwrap();
        let mut t = "\t- a".to_owned();
        apply(&mut t, &e);
        assert_eq!(t, "- a");
    }

    #[test]
    fn bold_wrap_and_unwrap() {
        let mut t = "hola mundo".to_owned();
        let e = wrap_selection(&t, 5, 10, "**");
        apply(&mut t, &e);
        assert_eq!(t, "hola **mundo**");
        let e = wrap_selection(&t, 5, 14, "**");
        apply(&mut t, &e);
        assert_eq!(t, "hola mundo");
    }

    #[test]
    fn finds_wikilinks() {
        assert_eq!(wikilink_at("ver [[Redes|las redes]] ya", 8).as_deref(), Some("Redes|las redes"));
        assert_eq!(wikilink_at("ver [[Redes]] ya", 1), None);
    }
}
