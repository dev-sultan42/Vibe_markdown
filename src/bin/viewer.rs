#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

//! Vibe Markdown — multi-window aware viewer entry point.

use std::path::{Path, PathBuf};

use muda::MenuEvent;
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    window::WindowId,
};
use vibe_markdown::viewer::{
    build_menu, spawn_window, MenuIds, OpenWhere, SpawnOptions, UserEvent, ViewerState, APP_TITLE,
};
use vibe_markdown::{pick_viewable_file, render_for_path, LoadKind};

fn main() -> wry::Result<()> {
    let event_loop: EventLoop<UserEvent> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let (menu, menu_ids) = build_menu();
    #[cfg(target_os = "macos")]
    {
        menu.init_for_nsapp();
    }

    let menu_proxy = proxy.clone();
    let MenuIds { open, new_window } = menu_ids;
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == open {
            let _ = menu_proxy.send_event(UserEvent::OpenDialog);
        } else if event.id == new_window {
            let _ = menu_proxy.send_event(UserEvent::NewWindow);
        }
    }));

    let initial_path: Option<PathBuf> = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .filter(|p| p.is_file());

    let mut state = ViewerState::new();
    let first = spawn_window(
        &event_loop,
        &proxy,
        SpawnOptions {
            initial_path: initial_path.as_deref(),
            position: state.next_cascade_offset(),
        },
    )?;
    let first_id = first.window.id();
    state.insert(first_id, first);

    event_loop.run(move |event, target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                state.remove(&window_id);
                if state.is_empty() {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Focused(true),
                ..
            } => {
                state.focus(window_id);
            }
            #[cfg(target_os = "macos")]
            Event::Opened { urls } => {
                for url in urls {
                    if let Ok(path) = url.to_file_path() {
                        let _ = proxy.send_event(UserEvent::OpenFile {
                            target: OpenWhere::New,
                            path,
                        });
                    }
                }
            }
            Event::UserEvent(UserEvent::NewWindow) => {
                if let Ok(w) = spawn_window(
                    target,
                    &proxy,
                    SpawnOptions {
                        initial_path: None,
                        position: state.next_cascade_offset(),
                    },
                ) {
                    let id = w.window.id();
                    state.insert(id, w);
                }
            }
            Event::UserEvent(UserEvent::OpenDialog) => {
                if let Some(path) = pick_viewable_file() {
                    let _ = proxy.send_event(UserEvent::OpenFile {
                        target: OpenWhere::Focused,
                        path,
                    });
                }
            }
            Event::UserEvent(UserEvent::OpenFile { target: where_to, path }) => {
                handle_open_file(&mut state, target, &proxy, where_to, path);
            }
            _ => {}
        }
    });
}

fn handle_open_file(
    state: &mut ViewerState,
    target: &EventLoopWindowTarget<UserEvent>,
    proxy: &EventLoopProxy<UserEvent>,
    where_to: OpenWhere,
    path: PathBuf,
) {
    if let Some(existing) = state.find_by_path(&path) {
        if let Some(w) = state.get(&existing) {
            w.window.set_focus();
        }
        state.focus(existing);
        return;
    }

    let resolved_id = match where_to {
        OpenWhere::Focused => state.focused(),
        OpenWhere::New => None,
        OpenWhere::Specific(id) => Some(id),
    };

    if let Some(id) = resolved_id {
        replace_in_window(state, id, &path);
    } else if let Ok(w) = spawn_window(
        target,
        proxy,
        SpawnOptions {
            initial_path: Some(&path),
            position: state.next_cascade_offset(),
        },
    ) {
        let id = w.window.id();
        state.insert(id, w);
    }
}

fn replace_in_window(state: &mut ViewerState, window_id: WindowId, path: &Path) {
    let Some(entry) = state.get_mut(&window_id) else {
        return;
    };
    match render_for_path(path) {
        LoadKind::Html(html) => {
            let _ = entry.webview.load_html(&html);
        }
        LoadKind::Url(url) => {
            let _ = entry.webview.load_url(&url);
        }
    }
    entry.current_path = Some(path.to_path_buf());
    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
        entry.window.set_title(&format!("{} — {}", APP_TITLE, name));
    }
}
