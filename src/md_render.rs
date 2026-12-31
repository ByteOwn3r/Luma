//! Reading view: Markdown rendered with egui (headings, lists, tasks, quotes, code,
//! tables, links and clickable `[[wikilinks]]`).

use crate::theme::{self, *};
use eframe::egui::{
    self, text::LayoutJob, Color32, CursorIcon, FontFamily, FontId, Frame, Margin, RichText, Sense,
    Stroke, TextFormat, Ui,
};
use pulldown_cmark::{CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd};


#[derive(Clone, PartialEq, Debug)]
pub enum Link {
    Url(String),
    Wiki(String),
}

#[derive(Clone, Default, Debug)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub dim: bool,
    pub mark: bool,
    pub tag: bool,
    pub link: Option<Link>,
}

#[derive(Debug)]
pub struct Item {
    /// (done, byte position of the `[ ]` in the text)
    pub task: Option<(bool, usize)>,
    pub blocks: Vec<Block>,
}

#[derive(Debug)]
pub enum Block {
    Heading(usize, Vec<Span>),
    Para(Vec<Span>),
    Code { text: String },
    Quote(Vec<Block>),
    List { ordered: Option<u64>, items: Vec<Item> },
    Rule,
    Table { head: Vec<Vec<Span>>, rows: Vec<Vec<Vec<Span>>> },
}

pub enum Action {
    Wiki(String),
    Url(String),
    /// Check or uncheck the task whose `[` is at this byte.
    Toggle(usize),
}

// ---------------------------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct TableB {
    head: Vec<Vec<Span>>,
    rows: Vec<Vec<Vec<Span>>>,
    cur: Vec<Vec<Span>>,
}

struct Builder {
    stack: Vec<Vec<Block>>,
    inline: Vec<Span>,
    bold: u32,
    italic: u32,
    strike: u32,
    links: Vec<Link>,
    lists: Vec<(Option<u64>, Vec<Item>)>,
    item_task: Vec<Option<(bool, usize)>>,
    offset: usize,
    heading: Option<usize>,
    code: Option<String>,
    meta: bool,
    table: Option<TableB>,
}

pub fn parse(src: &str) -> Vec<Block> {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_WIKILINKS
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut b = Builder {
        stack: vec![vec![]],
        inline: vec![],
        bold: 0,
        italic: 0,
        strike: 0,
        links: vec![],
        lists: vec![],
        item_task: vec![],
        offset: 0,
        heading: None,
        code: None,
        meta: false,
        table: None,
    };
    for (ev, range) in Parser::new_ext(src, opts).into_offset_iter() {
        b.offset = range.start;
        b.event(ev);
    }
    b.flush_inline();
    b.stack.into_iter().next().unwrap_or_default()
}

impl Builder {
    fn top(&mut self) -> &mut Vec<Block> {
        self.stack.last_mut().expect("pila vacía")
    }

    fn style(&self) -> Span {
        Span {
            bold: self.bold > 0,
            italic: self.italic > 0,
            strike: self.strike > 0,
            link: self.links.last().cloned(),
            ..Default::default()
        }
    }

    fn push_text(&mut self, t: &str) {
        if t.is_empty() {
            return;
        }
        for (piece, kind) in split_inline(t) {
            let mut s = self.style();
            s.text = piece;
            match kind {
                Piece::Plain => {}
                Piece::Mark => s.mark = true,
                Piece::Tag => s.tag = true,
            }
            self.inline.push(s);
        }
    }

    fn flush_inline(&mut self) {
        if self.inline.is_empty() {
            return;
        }
        let mut spans = std::mem::take(&mut self.inline);
        while spans.last().is_some_and(|s| s.text == "\n") {
            spans.pop();
        }
        if !spans.is_empty() {
            self.top().push(Block::Para(spans));
        }
    }

    fn event(&mut self, ev: Event) {
        match ev {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(t) => {
                if self.meta {
                    return;
                }
                if let Some(c) = &mut self.code {
                    c.push_str(&t);
                } else {
                    self.push_text(&t);
                }
            }
            Event::Code(t) => {
                let mut s = self.style();
                s.text = t.to_string();
                s.code = true;
                self.inline.push(s);
            }
            Event::SoftBreak | Event::HardBreak => self.push_text("\n"),
            Event::Rule => {
                self.flush_inline();
                self.top().push(Block::Rule);
            }
            Event::TaskListMarker(done) => {
                if let Some(t) = self.item_task.last_mut() {
                    *t = Some((done, self.offset));
                }
            }
            Event::Html(t) | Event::InlineHtml(t) => {
                if !self.meta {
                    let mut s = self.style();
                    s.text = t.to_string();
                    s.dim = true;
                    self.inline.push(s);
                }
            }
            Event::FootnoteReference(n) => self.push_text(&format!("[^{n}]")),
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush_inline();
                self.heading = Some(level as usize);
            }
            Tag::BlockQuote(_) => {
                self.flush_inline();
                self.stack.push(vec![]);
            }
            Tag::CodeBlock(kind) => {
                self.flush_inline();
                let _ = matches!(kind, CodeBlockKind::Fenced(_));
                self.code = Some(String::new());
            }
            Tag::List(first) => {
                self.flush_inline();
                self.lists.push((first, vec![]));
            }
            Tag::Item => {
                self.flush_inline();
                self.stack.push(vec![]);
                self.item_task.push(None);
            }
            Tag::Emphasis => self.italic += 1,
            Tag::Strong => self.bold += 1,
            Tag::Strikethrough => self.strike += 1,
            Tag::Link { link_type, dest_url, .. } => {
                let l = if matches!(link_type, LinkType::WikiLink { .. }) {
                    Link::Wiki(dest_url.to_string())
                } else {
                    Link::Url(dest_url.to_string())
                };
                self.links.push(l);
            }
            Tag::Image { dest_url, .. } => self.links.push(Link::Url(dest_url.to_string())),
            Tag::Table(_) => {
                self.flush_inline();
                self.table = Some(TableB::default());
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(t) = &mut self.table {
                    t.cur.clear();
                }
            }
            Tag::MetadataBlock(_) => self.meta = true,
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => self.flush_inline(),
            TagEnd::Heading(_) => {
                let spans = std::mem::take(&mut self.inline);
                let lvl = self.heading.take().unwrap_or(1);
                self.top().push(Block::Heading(lvl, spans));
            }
            TagEnd::BlockQuote(_) => {
                self.flush_inline();
                let inner = self.stack.pop().unwrap_or_default();
                self.top().push(Block::Quote(inner));
            }
            TagEnd::CodeBlock => {
                if let Some(text) = self.code.take() {
                    let text = text.trim_end_matches('\n').to_owned();
                    self.top().push(Block::Code { text });
                }
            }
            TagEnd::List(_) => {
                if let Some((ordered, items)) = self.lists.pop() {
                    self.top().push(Block::List { ordered, items });
                }
            }
            TagEnd::Item => {
                self.flush_inline();
                let blocks = self.stack.pop().unwrap_or_default();
                let task = self.item_task.pop().flatten();
                if let Some(l) = self.lists.last_mut() {
                    l.1.push(Item { task, blocks });
                }
            }
            TagEnd::Emphasis => self.italic = self.italic.saturating_sub(1),
            TagEnd::Strong => self.bold = self.bold.saturating_sub(1),
            TagEnd::Strikethrough => self.strike = self.strike.saturating_sub(1),
            TagEnd::Link | TagEnd::Image => {
                self.links.pop();
            }
            TagEnd::TableCell => {
                let spans = std::mem::take(&mut self.inline);
                if let Some(t) = &mut self.table {
                    t.cur.push(spans);
                }
            }
            TagEnd::TableHead => {
                if let Some(t) = &mut self.table {
                    t.head = std::mem::take(&mut t.cur);
                }
            }
            TagEnd::TableRow => {
                if let Some(t) = &mut self.table {
                    let r = std::mem::take(&mut t.cur);
                    t.rows.push(r);
                }
            }
            TagEnd::Table => {
                if let Some(t) = self.table.take() {
                    self.top().push(Block::Table { head: t.head, rows: t.rows });
                }
            }
            TagEnd::MetadataBlock(_) => self.meta = false,
            _ => {}
        }
    }
}

enum Piece {
    Plain,
    Mark,
    Tag,
}

/// Splits text to support `==highlight==` and `#tags` (unknown to pulldown-cmark).
fn split_inline(t: &str) -> Vec<(String, Piece)> {
    let cs: Vec<char> = t.chars().collect();
    let mut out: Vec<(String, Piece)> = Vec::new();
    let mut run = String::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '=' && cs.get(i + 1) == Some(&'=') {
            if let Some(j) = (i + 2..cs.len().saturating_sub(1)).find(|&j| cs[j] == '=' && cs[j + 1] == '=') {
                if j > i + 2 {
                    if !run.is_empty() {
                        out.push((std::mem::take(&mut run), Piece::Plain));
                    }
                    out.push((cs[i + 2..j].iter().collect(), Piece::Mark));
                    i = j + 2;
                    continue;
                }
            }
        }
        if cs[i] == '#'
            && (i == 0 || cs[i - 1].is_whitespace())
            && cs.get(i + 1).is_some_and(|c| c.is_alphanumeric() || *c == '_')
        {
            let mut j = i + 1;
            while j < cs.len() && (cs[j].is_alphanumeric() || matches!(cs[j], '_' | '-' | '/')) {
                j += 1;
            }
            if !run.is_empty() {
                out.push((std::mem::take(&mut run), Piece::Plain));
            }
            out.push((cs[i..j].iter().collect(), Piece::Tag));
            i = j;
            continue;
        }
        run.push(cs[i]);
        i += 1;
    }
    if !run.is_empty() {
        out.push((run, Piece::Plain));
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Painting
// ---------------------------------------------------------------------------------------------

struct Cx {
    action: Option<Action>,
    salt: usize,
    color: Color32,
    strike_all: bool,
    no_wrap: bool,
    scale: f32,
    spacing: f32,
}

pub fn show(ui: &mut Ui, blocks: &[Block], scale: f32, spacing: f32) -> Option<Action> {
    let mut cx = Cx { action: None, salt: 0, color: fg1(), strike_all: false, no_wrap: false, scale, spacing };
    ui.spacing_mut().item_spacing.y = 0.0; // we control the gaps ourselves
    blocks_ui(ui, blocks, &mut cx, 12.0);
    cx.action
}

fn blocks_ui(ui: &mut Ui, blocks: &[Block], cx: &mut Cx, gap: f32) {
    for (i, b) in blocks.iter().enumerate() {
        match b {
            Block::Heading(lvl, spans) => {
                if i > 0 {
                    ui.add_space(heading_size(*lvl) * 0.45);
                }
                text_block(ui, spans, heading_size(*lvl), heading_color(*lvl), true, cx);
                ui.add_space(gap * 0.6);
            }
            Block::Para(spans) => {
                let c = cx.color;
                text_block(ui, spans, BODY, c, false, cx);
                ui.add_space(gap);
            }
            Block::Code { text } => {
                code_block(ui, text);
                ui.add_space(gap);
            }
            Block::Quote(inner) => {
                let prev = cx.color;
                cx.color = fg3();
                let r = Frame::new()
                    .inner_margin(Margin { left: 16, right: 0, top: 0, bottom: 0 })
                    .show(ui, |ui| blocks_ui(ui, inner, cx, 6.0));
                cx.color = prev;
                let rect = r.response.rect;
                let bar = egui::Rect::from_min_max(
                    rect.left_top() + egui::vec2(0.0, 2.0),
                    egui::pos2(rect.left() + 3.0, rect.bottom() - 8.0),
                );
                ui.painter().rect_filled(bar, 1.5, yellow());
                ui.add_space(gap * 0.5);
            }
            Block::List { ordered, items } => {
                list_ui(ui, *ordered, items, cx);
                ui.add_space(gap * 0.5);
            }
            Block::Rule => {
                ui.add_space(6.0);
                let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(rect, 0.0, bg2());
                ui.add_space(gap + 4.0);
            }
            Block::Table { head, rows } => {
                table_ui(ui, head, rows, cx);
                ui.add_space(gap);
            }
        }
    }
}

fn list_ui(ui: &mut Ui, ordered: Option<u64>, items: &[Item], cx: &mut Cx) {
    let line_h = BODY * LINE * cx.scale * cx.spacing;
    let mut n = ordered.unwrap_or(1);
    for it in items {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = if ordered.is_some() { 28.0 } else { 20.0 };
            let sense = if it.task.is_some() { Sense::click() } else { Sense::hover() };
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, line_h), sense);
            if let Some((_, at)) = it.task {
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    cx.action = Some(Action::Toggle(at));
                }
            }
            let c = egui::pos2(rect.right() - 8.0, rect.center().y);
            let p = ui.painter();
            match it.task {
                Some((done, _)) => {
                    // Align with the visible first-line glyphs, above the line box center.
                    let center = egui::pos2(rect.right() - 9.0, rect.top() + line_h * 0.5 - BODY * 0.18 - 1.0);
                    let b = egui::Rect::from_center_size(center, egui::vec2(15.0, 15.0));
                    if done {
                        p.rect_filled(b, 4.0, green());
                        let s = Stroke::new(1.8, bg0_h());
                        p.line_segment([b.left_top() + egui::vec2(3.5, 7.5), b.left_top() + egui::vec2(6.3, 10.5)], s);
                        p.line_segment([b.left_top() + egui::vec2(6.3, 10.5), b.left_top() + egui::vec2(11.5, 4.5)], s);
                    } else {
                        p.rect_stroke(b, 4.0, Stroke::new(1.5, gray()), egui::StrokeKind::Inside);
                    }
                }
                None if ordered.is_some() => {
                    p.text(
                        egui::pos2(rect.right() - 4.0, rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        format!("{n}."),
                        FontId::proportional(BODY),
                        orange(),
                    );
                }
                None => {
                    p.circle_filled(c, 2.6, orange());
                }
            }
            let (prev_c, prev_s) = (cx.color, cx.strike_all);
            if it.task.is_some_and(|t| t.0) {
                cx.color = gray();
                cx.strike_all = true;
            }
            ui.vertical(|ui| blocks_ui(ui, &it.blocks, cx, 4.0));
            cx.color = prev_c;
            cx.strike_all = prev_s;
        });
        ui.add_space(2.0);
        n += 1;
    }
}

fn code_block(ui: &mut Ui, text: &str) {
    Frame::new()
        .fill(bg0_h())
        .corner_radius(7.0)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::horizontal().auto_shrink([false, true]).show(ui, |ui| {
                ui.add(
                    egui::Label::new(RichText::new(text).monospace().size(MONO).color(fg2()))
                        .wrap_mode(egui::TextWrapMode::Extend),
                );
            });
        });
}

fn table_ui(ui: &mut Ui, head: &[Vec<Span>], rows: &[Vec<Vec<Span>>], cx: &mut Cx) {
    cx.salt += 1;
    let id = ("md_table", cx.salt);
    cx.no_wrap = true; // cells fit their content; the table scrolls if it does not fit
    Frame::new()
        .stroke(Stroke::new(1.0, bg2()))
        .corner_radius(6.0)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            egui::ScrollArea::horizontal()
                .id_salt(id)
                .auto_shrink([true, true])
                .show(ui, |ui| {
                    egui::Grid::new(id).spacing([24.0, 8.0]).show(ui, |ui| {
                        for cell in head {
                            text_block(ui, cell, BODY, fg0(), true, cx);
                        }
                        ui.end_row();
                        for row in rows {
                            for cell in row {
                                let c = cx.color;
                                text_block(ui, cell, BODY, c, false, cx);
                            }
                            ui.end_row();
                        }
                    });
                });
        });
    cx.no_wrap = false;
}

fn text_block(ui: &mut Ui, spans: &[Span], size: f32, color: Color32, bold_all: bool, cx: &mut Cx) {
    if spans.is_empty() {
        return;
    }
    let width = if cx.no_wrap { f32::INFINITY } else { ui.available_width() };
    let (mut job, ranges) = build_job(spans, size, color, bold_all, cx.strike_all, width);
    for section in &mut job.sections {
        section.format.font_id.size *= cx.scale;
        if let Some(h) = section.format.line_height.as_mut() { *h *= cx.scale * cx.spacing; }
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::click());
    ui.painter().galley(rect.min, galley.clone(), color);
    if let Some(pos) = resp.hover_pos() {
        let idx = galley.cursor_from_pos(pos - rect.min).index;
        if let Some((_, _, link)) = ranges.iter().find(|(a, b, _)| idx >= *a && idx < *b) {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            if resp.clicked() {
                cx.action = Some(match link {
                    Link::Url(u) => Action::Url(u.clone()),
                    Link::Wiki(w) => Action::Wiki(w.clone()),
                });
            }
        }
    }
}

fn build_job(
    spans: &[Span],
    size: f32,
    color: Color32,
    bold_all: bool,
    strike_all: bool,
    width: f32,
) -> (LayoutJob, Vec<(usize, usize, Link)>) {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let mut ranges = Vec::new();
    let mut pos = 0usize;
    let line_h = if size > BODY { size * 1.35 } else { BODY * LINE };
    for s in spans {
        if s.text.is_empty() {
            continue;
        }
        let (family, italics) = if s.code {
            (FontFamily::Monospace, false)
        } else if bold_all || s.bold {
            (theme::bold(), s.italic)
        } else if s.italic {
            (theme::italic(), false)
        } else {
            (FontFamily::Proportional, false)
        };
        let mut c = match &s.link {
            Some(Link::Wiki(_)) => aqua(),
            Some(Link::Url(_)) => blue(),
            None if s.code => aqua(),
            None if s.dim => gray(),
            None if s.tag => purple(),
            None if s.mark => fg0(),
            None if s.bold && !bold_all => fg0(),
            None => color,
        };
        let struck = s.strike || strike_all;
        if s.strike {
            c = gray();
        }
        let fmt = TextFormat {
            font_id: FontId::new(if s.code { size * 0.9 } else { size }, family),
            color: c,
            background: if s.code {
                bg1()
            } else if s.mark {
                yellow().gamma_multiply(0.3)
            } else {
                Color32::TRANSPARENT
            },
            italics,
            underline: if s.link.is_some() { Stroke::new(1.0, c) } else { Stroke::NONE },
            strikethrough: if struck { Stroke::new(1.0, c) } else { Stroke::NONE },
            line_height: Some(line_h),
            ..Default::default()
        };
        job.append(&s.text, 0.0, fmt);
        let n = s.text.chars().count();
        if let Some(l) = &s.link {
            ranges.push((pos, pos + n, l.clone()));
        }
        pos += n;
    }
    (job, ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_blocks() {
        let src = "---\ntitulo: x\n---\n# Hola\n\nTexto con **negrita**, [[Nota|alias]] y [web](https://a.b).\n\n- [ ] uno\n- [x] dos\n  - sub\n\n1. a\n2. b\n\n> cita\n\n```\ncódigo\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n---\n";
        let blocks = parse(src);
        assert!(matches!(blocks[0], Block::Heading(1, _)), "el front matter no debe pintarse: {:?}", blocks.first());
        let kinds: Vec<&str> = blocks
            .iter()
            .map(|b| match b {
                Block::Heading(..) => "h",
                Block::Para(_) => "p",
                Block::Code { .. } => "code",
                Block::Quote(_) => "q",
                Block::List { .. } => "l",
                Block::Rule => "hr",
                Block::Table { .. } => "t",
            })
            .collect();
        assert_eq!(kinds, ["h", "p", "l", "l", "q", "code", "t", "hr"]);
        let Block::Para(spans) = &blocks[1] else { panic!() };
        assert!(spans.iter().any(|s| s.link == Some(Link::Wiki("Nota".into())) && s.text == "alias"));
        assert!(spans.iter().any(|s| s.link == Some(Link::Url("https://a.b".into()))));
        let Block::List { items, .. } = &blocks[2] else { panic!() };
        assert_eq!(items[0].task.map(|t| t.0), Some(false));
        assert_eq!(items[1].task.map(|t| t.0), Some(true));
        let at = items[1].task.unwrap().1;
        assert_eq!(&src[at..at + 3], "[x]");
    }
}
