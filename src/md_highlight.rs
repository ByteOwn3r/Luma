//! Markdown highlighting in the editor (source mode with a light "live preview"):
//! headings grow, bold shows as bold, links and tags get colour...
//! Key invariant: the `LayoutJob` text is EXACTLY the input text.

use crate::editing::{parse_prefix, Kind};
use crate::theme::{self, *};
use eframe::egui::{text::LayoutJob, Color32, FontFamily, FontId, Stroke, TextFormat};

fn dim() -> Color32 {
    bg4()
}

#[derive(Clone, Copy)]
struct Style {
    size: f32,
    bold: bool,
    italic: bool,
    strike: bool,
    underline: bool,
    mono: bool,
    color: Color32,
    bg: Color32,
}

impl Style {
    fn body() -> Style {
        Style {
            size: BODY,
            bold: false,
            italic: false,
            strike: false,
            underline: false,
            mono: false,
            color: fg1(),
            bg: Color32::TRANSPARENT,
        }
    }

    fn tf(&self) -> TextFormat {
        let family = if self.mono {
            FontFamily::Monospace
        } else if self.bold {
            theme::bold()
        } else if self.italic {
            theme::italic()
        } else {
            FontFamily::Proportional
        };
        TextFormat {
            font_id: FontId::new(self.size, family),
            color: self.color,
            background: self.bg,
            italics: self.italic && self.bold,
            underline: if self.underline { Stroke::new(1.0, self.color) } else { Stroke::NONE },
            strikethrough: if self.strike { Stroke::new(1.0, self.color) } else { Stroke::NONE },
            line_height: Some(BODY * LINE * if self.size > BODY { self.size / BODY } else { 1.0 }),
            ..Default::default()
        }
    }

    fn with_color(mut self, c: Color32) -> Style {
        self.color = c;
        self
    }
}

fn emit(job: &mut LayoutJob, text: &str, st: &Style) {
    if !text.is_empty() {
        job.append(text, 0.0, st.tf());
    }
}

pub fn layout(text: &str, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let body = Style::body();
    if text.is_empty() {
        job.append("", 0.0, body.tf());
        return job;
    }

    let lines: Vec<&str> = text.split('\n').collect();
    let last = lines.len() - 1;
    let mut fence: Option<String> = None;
    let mut front = false;

    for (i, line) in lines.iter().enumerate() {
        let nl = i != last;
        let mut line_style = body;

        let trimmed = line.trim_start();
        if i == 0 && line.trim_end() == "---" && lines.iter().skip(1).any(|l| l.trim_end() == "---") {
            front = true;
            line_style = Style { mono: true, size: MONO, color: dim(), ..body };
            emit(&mut job, line, &line_style);
        } else if front {
            line_style = Style { mono: true, size: MONO, color: gray(), ..body };
            if line.trim_end() == "---" {
                front = false;
                line_style.color = dim();
            }
            emit(&mut job, line, &line_style);
        } else if let Some(marker) = &fence {
            line_style = Style { mono: true, size: MONO, color: fg2(), bg: bg0_h(), ..body };
            if trimmed.starts_with(marker.as_str()) {
                fence = None;
                line_style.color = dim();
            }
            emit(&mut job, line, &line_style);
        } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let m: String = trimmed.chars().take(3).collect();
            fence = Some(m);
            line_style = Style { mono: true, size: MONO, color: dim(), bg: bg0_h(), ..body };
            emit(&mut job, line, &line_style);
        } else if let Some((level, hashes)) = heading(line) {
            let st = Style {
                size: heading_size(level),
                bold: true,
                color: heading_color(level),
                ..body
            };
            line_style = st;
            emit(&mut job, &line[..hashes], &st.with_color(dim()));
            inline(&mut job, &line[hashes..], st, false);
        } else if is_rule(line) {
            line_style = body.with_color(dim());
            emit(&mut job, line, &line_style);
        } else if let Some(p) = parse_prefix(line) {
            let mut st = body;
            let mut cursor;
            emit(&mut job, &line[..p.indent_end], &st);
            match p.kind {
                Kind::Quote => {
                    emit(&mut job, &line[p.indent_end..p.marker_end], &st.with_color(orange()));
                    st.color = fg3();
                    cursor = p.marker_end;
                }
                _ => {
                    let marker_style = Style { bold: true, ..st }.with_color(orange());
                    emit(&mut job, &line[p.indent_end..p.marker_end], &marker_style);
                    cursor = p.marker_end;
                    if let Some((ts, te, done)) = p.task {
                        emit(&mut job, &line[cursor..ts], &st);
                        let c = if done { green() } else { yellow() };
                        emit(&mut job, &line[ts..te], &Style { mono: true, size: BODY, ..st }.with_color(c));
                        cursor = te;
                        if done {
                            st.color = gray();
                            st.strike = true;
                        }
                    }
                }
            }
            let gap_end = p.total.max(cursor);
            if cursor < gap_end {
                emit(&mut job, &line[cursor..gap_end], &st);
            }
            line_style = st;
            inline(&mut job, &line[gap_end..], st, trimmed_table(line));
        } else {
            inline(&mut job, line, body, trimmed_table(line));
        }

        if nl {
            // Mandatory: the line break belongs to the last section of the line.
            let mut st = line_style;
            st.strike = false;
            st.underline = false;
            emit(&mut job, "\n", &st);
        }
    }
    job
}

/// Paints the background of the (byte) ranges without altering the text.
pub fn mark(job: &mut LayoutJob, marks: &[(std::ops::Range<usize>, Color32)]) {
    for (range, color) in marks {
        let mut out = Vec::with_capacity(job.sections.len() + 2);
        for sec in job.sections.drain(..) {
            let r = sec.byte_range.clone();
            let (a, b) = (range.start.max(r.start), range.end.min(r.end));
            if a >= b {
                out.push(sec);
                continue;
            }
            for (from, to, hit) in [(r.start, a, false), (a, b, true), (b, r.end, false)] {
                if from < to {
                    let mut piece = sec.clone();
                    piece.byte_range = from..to;
                    if from != r.start {
                        piece.leading_space = 0.0;
                    }
                    if hit {
                        piece.format.background = *color;
                    }
                    out.push(piece);
                }
            }
        }
        job.sections = out;
    }
}

fn trimmed_table(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

fn heading(line: &str) -> Option<(usize, usize)> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && line.as_bytes().get(hashes) == Some(&b' ') {
        Some((hashes, hashes + 1))
    } else {
        None
    }
}

fn is_rule(line: &str) -> bool {
    let t = line.trim();
    t.len() >= 3
        && (t.chars().all(|c| c == '-') || t.chars().all(|c| c == '*') || t.chars().all(|c| c == '_'))
}

fn find_char(cs: &[char], from: usize, c: char) -> Option<usize> {
    (from..cs.len()).find(|&i| cs[i] == c)
}

fn find_seq(cs: &[char], from: usize, a: char, b: char) -> Option<usize> {
    (from..cs.len().saturating_sub(1)).find(|&i| cs[i] == a && cs[i + 1] == b)
}

/// Is there a (single) closing `m` further on that is not part of a double marker?
fn has_single_close(cs: &[char], from: usize, m: char) -> bool {
    (from..cs.len()).any(|i| {
        cs[i] == m
            && cs.get(i + 1) != Some(&m)
            && (i == 0 || cs[i - 1] != m)
            && !cs[i - 1].is_whitespace()
    })
}

fn word_char(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric())
}

fn inline(job: &mut LayoutJob, s: &str, base: Style, table: bool) {
    let cs: Vec<char> = s.chars().collect();
    let n = cs.len();
    let (mut bold, mut ital, mut strike, mut mark) = (false, false, false, false);
    let mut run = String::new();
    let mut i = 0;

    macro_rules! cur {
        () => {{
            let mut st = base;
            st.bold |= bold;
            st.italic |= ital;
            st.strike |= strike;
            if bold || base.bold {
                st.color = if base.bold { base.color } else { fg0() };
            }
            if strike {
                st.color = gray();
            }
            if mark {
                st.bg = yellow().gamma_multiply(0.3);
                st.color = fg0();
            }
            st
        }};
    }
    macro_rules! flush {
        () => {
            if !run.is_empty() {
                emit(job, &run, &cur!());
                run.clear();
            }
        };
    }
    macro_rules! put {
        ($txt:expr, $st:expr) => {{
            flush!();
            let t: String = $txt;
            emit(job, &t, &$st);
        }};
    }

    while i < n {
        let c = cs[i];
        let next = cs.get(i + 1).copied();

        if c == '`' {
            if let Some(j) = find_char(&cs, i + 1, '`') {
                put!("`".into(), cur!().with_color(dim()));
                let code = Style { mono: true, size: MONO, bold: false, italic: false, color: aqua(), bg: bg1(), ..base };
                put!(cs[i + 1..j].iter().collect(), code);
                put!("`".into(), cur!().with_color(dim()));
                i = j + 1;
                continue;
            }
        }
        if c == '[' && next == Some('[') {
            if let Some(j) = find_seq(&cs, i + 2, ']', ']') {
                let mut link = cur!().with_color(aqua());
                link.underline = true;
                put!("[[".into(), cur!().with_color(dim()));
                put!(cs[i + 2..j].iter().collect(), link);
                put!("]]".into(), cur!().with_color(dim()));
                i = j + 2;
                continue;
            }
        }
        if c == '[' {
            if let Some(close) = find_char(&cs, i + 1, ']') {
                if cs.get(close + 1) == Some(&'(') {
                    if let Some(end) = find_char(&cs, close + 2, ')') {
                        let mut link = cur!().with_color(blue());
                        link.underline = true;
                        put!("[".into(), cur!().with_color(dim()));
                        put!(cs[i + 1..close].iter().collect(), link);
                        put!("](".into(), cur!().with_color(dim()));
                        put!(cs[close + 2..end].iter().collect(), cur!().with_color(dim()));
                        put!(")".into(), cur!().with_color(dim()));
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        if (c == '*' || c == '_') && next == Some(c) {
            let prev = if i > 0 { cs.get(i - 1) } else { None };
            let can_open = c == '*' || !word_char(prev);
            let can_close = c == '*' || !word_char(cs.get(i + 2));
            if bold && can_close {
                put!(format!("{c}{c}"), cur!().with_color(dim()));
                bold = false;
                i += 2;
                continue;
            } else if !bold && can_open && find_seq(&cs, i + 2, c, c).is_some() {
                put!(format!("{c}{c}"), cur!().with_color(dim()));
                bold = true;
                i += 2;
                continue;
            }
        }
        if (c == '*' || c == '_') && next != Some(c) {
            let prev = if i > 0 { cs.get(i - 1) } else { None };
            let can_open = (c == '*' || !word_char(prev)) && next.is_some_and(|x| !x.is_whitespace());
            let can_close = (c == '*' || !word_char(next.as_ref())) && prev.is_some_and(|x| !x.is_whitespace());
            if ital && can_close {
                put!(c.to_string(), cur!().with_color(dim()));
                ital = false;
                i += 1;
                continue;
            } else if !ital && can_open && has_single_close(&cs, i + 1, c) {
                put!(c.to_string(), cur!().with_color(dim()));
                ital = true;
                i += 1;
                continue;
            }
        }
        if c == '~' && next == Some('~') {
            if strike {
                put!("~~".into(), cur!().with_color(dim()));
                strike = false;
                i += 2;
                continue;
            } else if find_seq(&cs, i + 2, '~', '~').is_some() {
                put!("~~".into(), cur!().with_color(dim()));
                strike = true;
                i += 2;
                continue;
            }
        }
        if c == '=' && next == Some('=') {
            if mark {
                put!("==".into(), cur!().with_color(dim()));
                mark = false;
                i += 2;
                continue;
            } else if find_seq(&cs, i + 2, '=', '=').is_some() {
                put!("==".into(), cur!().with_color(dim()));
                mark = true;
                i += 2;
                continue;
            }
        }
        if c == '#' && (i == 0 || cs[i - 1].is_whitespace()) && next.is_some_and(|x| x.is_alphanumeric() || x == '_') {
            let mut j = i + 1;
            while j < n && (cs[j].is_alphanumeric() || matches!(cs[j], '_' | '-' | '/')) {
                j += 1;
            }
            put!(cs[i..j].iter().collect(), cur!().with_color(purple()));
            i = j;
            continue;
        }
        if table && c == '|' {
            put!("|".into(), cur!().with_color(dim()));
            i += 1;
            continue;
        }
        run.push(c);
        i += 1;
    }
    flush!();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(s: &str) {
        let job = layout(s, 600.0);
        assert_eq!(job.text, s, "el texto del job debe ser idéntico al original");
    }

    #[test]
    fn text_is_preserved_exactly() {
        for s in [
            "",
            "\n",
            "hola",
            "# Título\n\ntexto **negrita** y *cursiva* y `código` y ~~tachado~~ y ==marca==",
            "- [ ] tarea\n- [x] hecha\n  - sub\n1. uno\n2) dos\n> cita\n> > anidada",
            "```rust\nfn main() {}\n```\nfuera",
            "---\ntitulo: x\n---\n# H1\n",
            "[[Nota|alias]] [web](https://x.y) #etiqueta #a/b | tabla | x |",
            "**sin cerrar y _ suelto * y ** rarezas ``` ~~ == [[ ]] [x](",
            "ñandú — áéíóú 日本語 😀 **ñ**",
            "snake_case_name y 2*3*4 y a_b_c",
            "| a | b |\n|---|---|\n| 1 | 2 |\n",
            "\n\n\n- \n-\n1.\n> \n#\n# \n",
        ] {
            same(s);
        }
    }

    #[test]
    fn headings_are_bigger_and_snake_case_is_not_italic() {
        let job = layout("# Hola\ntexto", 600.0);
        assert!(job.sections[0].format.font_id.size > job.sections.last().unwrap().format.font_id.size);
        let job = layout("snake_case_name", 600.0);
        assert!(job.sections.iter().all(|s| !s.format.italics && s.format.font_id.family != theme::italic()));
    }
}
