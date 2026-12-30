//! Markdown to HTML for the mobile reader, using the desktop Markdown parser.
use pulldown_cmark::{html, CowStr, Event, LinkType, Options, Parser, Tag};

fn note_url(target: &str) -> String {
    let mut out = String::from("luma-note:");
    for byte in target.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            use std::fmt::Write;
            write!(&mut out, "%{byte:02X}").unwrap();
        }
    }
    out
}

pub fn render(source: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_WIKILINKS
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_FOOTNOTES;
    let mut metadata = false;
    let events = Parser::new_ext(source, options).filter_map(|event| {
        if matches!(&event, Event::Start(Tag::MetadataBlock(_))) {
            metadata = true;
            return None;
        }
        if matches!(&event, Event::End(pulldown_cmark::TagEnd::MetadataBlock(_))) {
            metadata = false;
            return None;
        }
        if metadata {
            return None;
        }
        Some(match event {
            // Match the desktop reader's visible single line breaks.
            Event::SoftBreak => Event::HardBreak,
            // Display raw HTML as text in the note.
            Event::Html(t) | Event::InlineHtml(t) => Event::Text(t),
            Event::Start(Tag::Link {
                link_type: LinkType::WikiLink { .. },
                dest_url,
                title,
                id,
            }) => Event::Start(Tag::Link {
                link_type: LinkType::Inline,
                dest_url: CowStr::from(note_url(&dest_url)),
                title,
                id,
            }),
            other => other,
        })
    });
    let mut output = String::new();
    html::push_html(&mut output, events);
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_blocks_and_line_breaks() {
        let html = render("# Title\n\nOne\nTwo\n\n- [x] Done\n\n> Quote\n\n```\ncode\n```");
        for part in [
            "<h1>",
            "One<br",
            "<ul>",
            "checkbox",
            "<blockquote>",
            "<pre><code>",
        ] {
            assert!(html.contains(part), "{part}: {html}");
        }
    }
    #[test]
    fn renders_tables_links_and_metadata() {
        let html = render(
            "---\ntitle: hidden\n---\n\n[[My Note|Alias]]\n\n| A | B |\n|---|---|\n| 1 | 2 |",
        );
        assert!(html.contains("luma-note:My%20Note"));
        assert!(html.contains("Alias"));
        assert!(html.contains("<table>"));
        assert!(!html.contains("hidden"));
    }
}
