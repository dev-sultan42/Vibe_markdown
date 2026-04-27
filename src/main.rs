// Hide the console window on Windows release builds (no-op on macOS).
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod ascii_tables;
mod markdown;
mod template;

use std::fs;
use std::path::{Path, PathBuf};

use muda::{
    accelerator::{Accelerator, Code, Modifiers},
    AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy},
    window::WindowBuilder,
};
use wry::{DragDropEvent, WebViewBuilder};

#[derive(Debug, Clone)]
enum UserEvent {
    OpenFile(PathBuf),
    OpenDialog,
}

#[derive(Debug, Clone, Copy)]
enum FileKind {
    Markdown,
    PlainText,
    Pdf,
}

fn detect_kind(path: &Path) -> FileKind {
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

enum LoadKind {
    Html(String),
    Url(String),
}

/// Percent-encode a filesystem path for use in a `file://` URL. WKWebView is
/// permissive but spaces and Korean codepoints need encoding to avoid the
/// CP949-fallback heuristic kicking in on the URL itself.
fn file_url(path: &Path) -> String {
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

fn pick_viewable_file() -> Option<PathBuf> {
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

fn forward_menu_events(proxy: EventLoopProxy<UserEvent>, open_id: muda::MenuId) {
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == open_id {
            let _ = proxy.send_event(UserEvent::OpenDialog);
        }
    }));
}

fn read_note(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("파일 읽기 실패: {} ({})", path.display(), e))
}

fn render_for_path(path: &Path) -> LoadKind {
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

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn build_menu() -> (Menu, muda::MenuId) {
    let menu = Menu::new();

    let app_m = Submenu::new("Vibe Markdown", true);
    let _ = app_m.append_items(&[
        &PredefinedMenuItem::about(
            Some("About Vibe Markdown"),
            Some(AboutMetadata {
                name: Some("Vibe Markdown".into()),
                version: Some(env!("CARGO_PKG_VERSION").into()),
                ..Default::default()
            }),
        ),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(None),
        &PredefinedMenuItem::hide_others(None),
        &PredefinedMenuItem::show_all(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::quit(Some("Quit Vibe Markdown")),
    ]);

    let open_item = MenuItem::new(
        "Open…",
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyO)),
    );
    let open_id = open_item.id().clone();

    let file_m = Submenu::new("File", true);
    let _ = file_m.append_items(&[
        &open_item,
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::close_window(None),
        &PredefinedMenuItem::quit(None),
    ]);

    let edit_m = Submenu::new("Edit", true);
    let _ = edit_m.append_items(&[
        &PredefinedMenuItem::copy(None),
        &PredefinedMenuItem::select_all(None),
    ]);

    let _ = menu.append_items(&[&app_m, &file_m, &edit_m]);

    (menu, open_id)
}

fn main() -> wry::Result<()> {
    let event_loop: EventLoop<UserEvent> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let (menu, open_id) = build_menu();
    #[cfg(target_os = "macos")]
    {
        menu.init_for_nsapp();
    }
    forward_menu_events(proxy.clone(), open_id);

    // Initial path: argv[1], if present and exists.
    let initial_path: Option<PathBuf> = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .filter(|p| p.is_file());

    let title = initial_path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("Vibe Markdown")
        .to_string();

    let window = WindowBuilder::new()
        .with_title(format!("Vibe Markdown — {}", title))
        .with_inner_size(LogicalSize::new(1000.0, 760.0))
        .with_min_inner_size(LogicalSize::new(360.0, 240.0))
        .with_position(LogicalPosition::new(120.0, 120.0))
        .build(&event_loop)
        .map_err(|e| wry::Error::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;

    let initial_load: LoadKind = match &initial_path {
        Some(p) => render_for_path(p),
        None => LoadKind::Html(template::build_empty_page()),
    };

    let dnd_proxy = proxy.clone();
    let mut builder = WebViewBuilder::new(&window)
        .with_devtools(cfg!(debug_assertions))
        .with_drag_drop_handler(move |event| match event {
            DragDropEvent::Drop { paths, .. } => {
                if let Some(path) = paths.into_iter().find(|p| p.is_file()) {
                    let _ = dnd_proxy.send_event(UserEvent::OpenFile(path));
                }
                true
            }
            DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => true,
            _ => false,
        });
    builder = match initial_load {
        LoadKind::Html(html) => builder.with_html(html),
        LoadKind::Url(url) => builder.with_url(url),
    };
    let webview = builder.build()?;

    // Push subsequent file opens (macOS "Open With" while running) through
    // the user-event channel so we can update the live WebView.
    {
        let proxy = proxy.clone();
        // tao surfaces NSApplicationDelegate's `application:openFiles:` as
        // Event::Opened on macOS. We forward the first path through the
        // user-event channel below — see the run() match arm.
        let _ = proxy; // silence unused warning when Opened isn't supported.
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            #[cfg(target_os = "macos")]
            Event::Opened { urls } => {
                if let Some(url) = urls.into_iter().next() {
                    if let Ok(path) = url.to_file_path() {
                        let _ = proxy.send_event(UserEvent::OpenFile(path));
                    }
                }
            }
            Event::UserEvent(UserEvent::OpenFile(path)) => {
                match render_for_path(&path) {
                    LoadKind::Html(html) => {
                        let _ = webview.load_html(&html);
                    }
                    LoadKind::Url(url) => {
                        let _ = webview.load_url(&url);
                    }
                }
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    window.set_title(&format!("Vibe Markdown — {}", name));
                }
            }
            Event::UserEvent(UserEvent::OpenDialog) => {
                if let Some(path) = pick_viewable_file() {
                    let _ = proxy.send_event(UserEvent::OpenFile(path));
                }
            }
            _ => {}
        }
    });
}
