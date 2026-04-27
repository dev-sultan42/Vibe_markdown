//! Markdown → HTML pipeline. Strips YAML frontmatter, normalizes ASCII
//! box-drawing tables, and feeds the result to pulldown-cmark with the
//! GFM-flavored extensions (tables, strikethrough, tasklists) enabled.

use pulldown_cmark::{html, Options, Parser};

use crate::ascii_tables::convert_ascii_tables_to_gfm;

#[derive(Debug, Clone)]
pub struct RenderedNote {
    pub title: String,
    pub html: String,
}

/// Trim leading YAML frontmatter (a `---` fenced block at byte 0) and pull a
/// `title:` field out of it when present. The body returned is the markdown
/// after the closing `---`. If frontmatter is absent we fall back to the
/// first non-empty `# heading` for the title.
fn split_frontmatter(src: &str) -> (Option<String>, &str) {
    let trimmed_start = src.trim_start_matches(|c| c == '\u{feff}');
    if !trimmed_start.starts_with("---") {
        return (None, src);
    }
    let after = &trimmed_start[3..];
    // Require a newline immediately after the opening `---`.
    let rest = match after.strip_prefix('\n') {
        Some(s) => s,
        None => match after.strip_prefix("\r\n") {
            Some(s) => s,
            None => return (None, src),
        },
    };
    // Find the closing `---` on its own line.
    let mut close_idx: Option<usize> = None;
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        if trimmed == "---" {
            close_idx = Some(offset + line.len());
            break;
        }
        offset += line.len();
    }
    let close = match close_idx {
        Some(c) => c,
        None => return (None, src),
    };
    let yaml = &rest[..offset];
    let body = &rest[close..];
    // Pull the `title:` line out of the YAML, very loosely (no full parser).
    let mut title: Option<String> = None;
    for line in yaml.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("title:") {
            let mut v = rest.trim().to_string();
            if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
                v = v[1..v.len() - 1].replace("\\\"", "\"");
            } else if v.starts_with('\'') && v.ends_with('\'') && v.len() >= 2 {
                v = v[1..v.len() - 1].to_string();
            }
            if !v.is_empty() {
                title = Some(v);
            }
            break;
        }
    }
    // Skip the leading newline just after the closing `---` for cleaner body.
    let body = body
        .strip_prefix('\n')
        .or_else(|| body.strip_prefix("\r\n"))
        .unwrap_or(body);
    (title, body)
}

fn first_heading(src: &str) -> Option<String> {
    for line in src.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("# ") {
            let s = rest.trim().to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

pub fn render(source: &str, fallback_title: &str) -> RenderedNote {
    let (frontmatter_title, body) = split_frontmatter(source);
    let normalized = convert_ascii_tables_to_gfm(body);

    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_SMART_PUNCTUATION);

    let parser = Parser::new_ext(&normalized, opts);
    let mut html_out = String::with_capacity(normalized.len() * 3 / 2);
    html::push_html(&mut html_out, parser);

    let title = frontmatter_title
        .or_else(|| first_heading(&normalized))
        .unwrap_or_else(|| fallback_title.to_string());

    RenderedNote {
        title,
        html: html_out,
    }
}
