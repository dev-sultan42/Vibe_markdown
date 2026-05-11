//! 새 윈도우 + WebView 생성 헬퍼.
//!
//! 한 호출이 1개의 `Window`와 1개의 `WebView`를 만들어 `EditorWindow`로
//! 묶어 반환한다. IPC/드래그앤드롭 핸들러는 자기 `WindowId`를 캡처해
//! 이벤트에 첨부한다.

use std::path::{Path, PathBuf};

use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event_loop::{EventLoopProxy, EventLoopWindowTarget},
    window::WindowBuilder,
};
use wry::{DragDropEvent, WebViewBuilder};

use crate::editor::state::EditorWindow;
use crate::{load_for_editor, template};

use super::menu::APP_TITLE;

/// `editor` 바이너리의 user event 타입. `src/bin/editor.rs`와 시그니처를 맞춘다.
#[derive(Debug, Clone)]
pub enum UserEvent {
    OpenFile {
        target: OpenWhere,
        path: PathBuf,
    },
    OpenDialog,
    NewWindow,
    SaveContent {
        window_id: tao::window::WindowId,
        content: String,
    },
    RenderContent {
        window_id: tao::window::WindowId,
        content: String,
    },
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
) -> wry::Result<EditorWindow> {
    let title_suffix = opts
        .initial_path
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or(APP_TITLE)
        .to_string();

    let window = WindowBuilder::new()
        .with_title(format!("{} — {}", APP_TITLE, title_suffix))
        .with_inner_size(LogicalSize::new(1100.0, 800.0))
        .with_min_inner_size(LogicalSize::new(420.0, 280.0))
        .with_position(LogicalPosition::new(opts.position.0, opts.position.1))
        .build(event_loop)
        .map_err(|e| {
            wry::Error::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
        })?;

    let window_id = window.id();

    let initial_html = match opts.initial_path {
        Some(p) => match load_for_editor(p) {
            Ok(load) => template::build_editor_page(
                &load.title,
                &load.rendered_html,
                &load.label,
                &load.raw_source,
            ),
            Err(_) => template::build_empty_editor_page(),
        },
        None => template::build_empty_editor_page(),
    };

    let dnd_proxy = proxy.clone();
    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new(&window)
        .with_devtools(cfg!(debug_assertions))
        .with_html(initial_html)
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
        })
        .with_ipc_handler(move |request| {
            let body = request.body();
            let (action, payload) = match body.split_once('\n') {
                Some((a, p)) => (a, p),
                None => (body.as_str(), ""),
            };
            match action {
                "save" => {
                    let _ = ipc_proxy.send_event(UserEvent::SaveContent {
                        window_id,
                        content: payload.to_string(),
                    });
                }
                "render" => {
                    let _ = ipc_proxy.send_event(UserEvent::RenderContent {
                        window_id,
                        content: payload.to_string(),
                    });
                }
                _ => {}
            }
        })
        .build()?;

    Ok(EditorWindow {
        window,
        webview,
        current_path: opts.initial_path.map(|p| p.to_path_buf()),
    })
}
