#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

//! Vibe Markdown Editor — multi-window aware entry point.

use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use muda::MenuEvent;
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    window::WindowId,
};
use vibe_markdown::editor::{
    build_menu, spawn_window, AppState, MenuIds, OpenWhere, SpawnOptions, UserEvent, APP_TITLE,
};
use vibe_markdown::{detect_kind, pick_viewable_file, template, FileKind};

fn b64(s: &str) -> String {
    B64.encode(s.as_bytes())
}

fn save_dialog_for_markdown(suggested: Option<&str>) -> Option<PathBuf> {
    let mut dlg = rfd::FileDialog::new()
        .add_filter("Markdown", &["md", "markdown", "mdx", "mdown", "mkd"])
        .add_filter("Plain text", &["txt", "log"]);
    if let Some(name) = suggested {
        dlg = dlg.set_file_name(name);
    }
    dlg.save_file()
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn main() -> wry::Result<()> {
    let event_loop: EventLoop<UserEvent> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let (menu, menu_ids) = build_menu();
    #[cfg(target_os = "macos")]
    {
        menu.init_for_nsapp();
    }

    let menu_proxy = proxy.clone();
    let MenuIds {
        open,
        save: _save,
        save_as: _save_as,
        new_window,
    } = menu_ids;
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

    let mut state = AppState::new();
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
            Event::UserEvent(UserEvent::SaveContent { window_id, content }) => {
                handle_save(&mut state, window_id, content);
            }
            Event::UserEvent(UserEvent::RenderContent { window_id, content }) => {
                handle_render(&state, window_id, content);
            }
            _ => {}
        }
    });
}

fn handle_open_file(
    state: &mut AppState,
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
    } else {
        if let Ok(w) = spawn_window(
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
}

fn replace_in_window(state: &mut AppState, window_id: WindowId, path: &Path) {
    let Some(entry) = state.get_mut(&window_id) else {
        return;
    };
    match vibe_markdown::load_for_editor(path) {
        Ok(load) => {
            let html = template::build_editor_page(
                &load.title,
                &load.rendered_html,
                &load.label,
                &load.raw_source,
            );
            let _ = entry.webview.load_html(&html);
            entry.current_path = Some(path.to_path_buf());
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                entry.window.set_title(&format!("{} — {}", APP_TITLE, name));
            }
        }
        Err(msg) => {
            // Surface the load error through the editor toast by reusing the
            // after-save callback path (the template has no dedicated afterLoad hook).
            let js = format!(
                "window.__vibe && window.__vibe.afterSave(false, {});",
                json_str(&msg)
            );
            let _ = entry.webview.evaluate_script(&js);
        }
    }
}

fn handle_save(state: &mut AppState, window_id: WindowId, content: String) {
    let Some(entry) = state.get_mut(&window_id) else {
        return;
    };

    let target_path: Option<PathBuf> = entry
        .current_path
        .clone()
        .or_else(|| save_dialog_for_markdown(Some("untitled.md")));
    let target_path = match target_path {
        Some(p) => p,
        None => {
            let _ = entry.webview.evaluate_script(
                "window.__vibe && window.__vibe.afterSave(false, '저장이 취소되었습니다.');",
            );
            return;
        }
    };

    if target_path.exists() {
        let mut bak = target_path.clone();
        let new_ext = match target_path.extension().and_then(|e| e.to_str()) {
            Some(ext) => format!("{}.bak", ext),
            None => "bak".to_string(),
        };
        bak.set_extension(new_ext);
        let _ = fs::copy(&target_path, &bak);
    }

    match fs::write(&target_path, &content) {
        Ok(()) => {
            entry.current_path = Some(target_path.clone());
            if let Some(name) = target_path.file_name().and_then(|s| s.to_str()) {
                entry.window.set_title(&format!("{} — {}", APP_TITLE, name));
            }
            let msg = format!(
                "저장됨: {}",
                target_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("file")
            );
            let js = format!(
                "window.__vibe && window.__vibe.afterSave(true, {});",
                json_str(&msg)
            );
            let _ = entry.webview.evaluate_script(&js);
        }
        Err(e) => {
            let msg = format!("저장 실패: {}", e);
            let js = format!(
                "window.__vibe && window.__vibe.afterSave(false, {});",
                json_str(&msg)
            );
            let _ = entry.webview.evaluate_script(&js);
        }
    }
}

fn handle_render(state: &AppState, window_id: WindowId, content: String) {
    let Some(entry) = state.get(&window_id) else {
        return;
    };
    let kind = entry
        .current_path
        .as_deref()
        .map(detect_kind)
        .unwrap_or(FileKind::Markdown);

    let html = match kind {
        FileKind::Markdown | FileKind::Pdf => template::render_markdown_body(&content, "Vibe Markdown"),
        FileKind::PlainText => {
            let escaped = content
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            format!("<pre class=\"plain-text\">{}</pre>", escaped)
        }
    };
    let js = format!(
        "window.__vibe && window.__vibe._afterRender && window.__vibe._afterRender('{}');",
        b64(&html)
    );
    let _ = entry.webview.evaluate_script(&js);
}
