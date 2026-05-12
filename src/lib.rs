//! Shared library for the Vibe Markdown viewer and editor binaries.
//!
//! Both `src/bin/viewer.rs` and `src/bin/editor.rs` build on top of this
//! library so the markdown pipeline, HTML template, and rendering helpers
//! stay in lock-step across the two products.

#[cfg(feature = "editor")]
pub mod editor;

pub mod viewer;
pub mod ascii_tables;
pub mod markdown;
pub mod template;

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
pub enum FileKind {
    Markdown,
    PlainText,
    Pdf,
}

pub fn detect_kind(path: &Path) -> FileKind {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => FileKind::Pdf,
        "md" | "markdown" | "mdown" | "mkd" | "mdx" => FileKind::Markdown,
        _ => FileKind::PlainText,
    }
}

pub enum LoadKind {
    Html(String),
    Url(String),
}

/// Percent-encode a filesystem path for use in a `file://` URL. WKWebView is
/// permissive but spaces and Korean codepoints need encoding to avoid the
/// CP949-fallback heuristic kicking in on the URL itself.
pub fn file_url(path: &Path) -> String {
    let s = path.to_string_lossy();
    let mut out = String::from("file://");
    for c in s.chars() {
        match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' | '/' => out.push(c),
            _ => {
                let mut buf = [0u8; 4];
                for b in c.encode_utf8(&mut buf).bytes() {
                    out.push_str(&format!("%{:02X}", b));
                }
            }
        }
    }
    out
}

pub fn pick_viewable_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            "Viewable",
            &[
                "md", "markdown", "mdx", "mdown", "mkd", "txt", "log", "pdf",
            ],
        )
        .add_filter("Markdown", &["md", "markdown", "mdx", "mdown", "mkd"])
        .add_filter("Plain text", &["txt", "log"])
        .add_filter("PDF", &["pdf"])
        .pick_file()
}

pub fn read_note(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("파일 읽기 실패: {} ({})", path.display(), e))
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Result of loading a file specifically for the editor: both the raw
/// source (for the textarea) and the rendered HTML (for the preview pane).
#[derive(Debug, Clone)]
pub struct EditorLoad {
    pub title: String,
    pub label: String,
    pub raw_source: String,
    pub rendered_html: String,
}

pub fn load_for_editor(path: &Path) -> Result<EditorLoad, String> {
    let label = path.display().to_string();
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Vibe Markdown")
        .to_string();

    match detect_kind(path) {
        FileKind::Pdf => Err("PDF 파일은 편집할 수 없습니다.".into()),
        FileKind::Markdown => {
            let src = read_note(path)?;
            let rendered = markdown::render(&src, &fallback_title);
            Ok(EditorLoad {
                title: rendered.title,
                label,
                raw_source: src,
                rendered_html: rendered.html,
            })
        }
        FileKind::PlainText => {
            let src = read_note(path)?;
            let html = format!("<pre class=\"plain-text\">{}</pre>", html_escape(&src));
            Ok(EditorLoad {
                title: fallback_title,
                label,
                raw_source: src,
                rendered_html: html,
            })
        }
    }
}

pub fn render_for_path(path: &Path) -> LoadKind {
    let label = path.display().to_string();
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Vibe Markdown")
        .to_string();

    match detect_kind(path) {
        FileKind::Pdf => LoadKind::Url(file_url(path)),
        FileKind::Markdown => match read_note(path) {
            Ok(src) => {
                let rendered = markdown::render(&src, &fallback_title);
                LoadKind::Html(template::build_page(&rendered.title, &rendered.html, &label))
            }
            Err(msg) => LoadKind::Html(template::build_page(
                &fallback_title,
                &format!(
                    "<p style=\"color:#b34;font-family:monospace;\">{}</p>",
                    html_escape(&msg)
                ),
                &label,
            )),
        },
        FileKind::PlainText => match read_note(path) {
            Ok(src) => {
                let body = format!("<pre class=\"plain-text\">{}</pre>", html_escape(&src));
                LoadKind::Html(template::build_page(&fallback_title, &body, &label))
            }
            Err(msg) => LoadKind::Html(template::build_page(
                &fallback_title,
                &format!(
                    "<p style=\"color:#b34;font-family:monospace;\">{}</p>",
                    html_escape(&msg)
                ),
                &label,
            )),
        },
    }
}
