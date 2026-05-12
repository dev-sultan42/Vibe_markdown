//! 새 윈도우 + WebView 생성 헬퍼.

use std::path::{Path, PathBuf};

use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event_loop::{EventLoopProxy, EventLoopWindowTarget},
    window::WindowBuilder,
};
use wry::{DragDropEvent, WebViewBuilder};

use crate::viewer::state::ViewerWindow;
use crate::{render_for_path, template, LoadKind};

use super::menu::APP_TITLE;

#[derive(Debug, Clone)]
pub enum UserEvent {
    OpenFile { target: OpenWhere, path: PathBuf },
    OpenDialog,
    NewWindow,
}

#[derive(Debug, Clone, Copy)]
pub enum OpenWhere {
    Focused,
    New,
    Specific(tao::window::WindowId),
}

pub struct SpawnOptions<'a> {
    pub initial_path: Option<&'a Path>,
    pub position: (f64, f64),
}

pub fn spawn_window(
    event_loop: &EventLoopWindowTarget<UserEvent>,
    proxy: &EventLoopProxy<UserEvent>,
    opts: SpawnOptions<'_>,
) -> wry::Result<ViewerWindow> {
    let title_suffix = opts
        .initial_path
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or(APP_TITLE)
        .to_string();

    let window = WindowBuilder::new()
        .with_title(format!("{} — {}", APP_TITLE, title_suffix))
        .with_inner_size(LogicalSize::new(1000.0, 760.0))
        .with_min_inner_size(LogicalSize::new(360.0, 240.0))
        .with_position(LogicalPosition::new(opts.position.0, opts.position.1))
        .build(event_loop)
        .map_err(|e| {
            wry::Error::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
        })?;

    let window_id = window.id();

    let initial_load: LoadKind = match opts.initial_path {
        Some(p) => render_for_path(p),
        None => LoadKind::Html(template::build_empty_page()),
    };

    let dnd_proxy = proxy.clone();
    let mut builder = WebViewBuilder::new(&window)
        .with_devtools(cfg!(debug_assertions))
        .with_drag_drop_handler(move |event| match event {
            DragDropEvent::Drop { paths, .. } => {
                if let Some(path) = paths.into_iter().find(|p| p.is_file()) {
                    let _ = dnd_proxy.send_event(UserEvent::OpenFile {
                        target: OpenWhere::Specific(window_id),
                        path,
                    });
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

    Ok(ViewerWindow {
        window,
        webview,
        current_path: opts.initial_path.map(|p| p.to_path_buf()),
    })
}
