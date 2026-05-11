//! muda 메뉴 빌더. 다중 윈도우에서도 메뉴 객체는 1개만 존재한다.
//!
//! 메뉴 클릭은 글로벌 핸들러 1개에서 처리되며, "현재 포커스된 윈도우"를
//! `AppState::focused`로부터 가져와 라우팅한다.

use muda::{
    accelerator::{Accelerator, Code, Modifiers},
    AboutMetadata, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu,
};

pub const APP_TITLE: &str = "Vibe Markdown Editor";

/// 메뉴 클릭 라우팅에 필요한 ID 묶음.
pub struct MenuIds {
    pub open: MenuId,
    pub save: MenuId,
    pub save_as: MenuId,
    pub new_window: MenuId,
}

pub fn build_menu() -> (Menu, MenuIds) {
    let menu = Menu::new();

    let app_m = Submenu::new(APP_TITLE, true);
    let _ = app_m.append_items(&[
        &PredefinedMenuItem::about(
            Some(&format!("About {}", APP_TITLE)),
            Some(AboutMetadata {
                name: Some(APP_TITLE.into()),
                version: Some(env!("CARGO_PKG_VERSION").into()),
                ..Default::default()
            }),
        ),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(None),
        &PredefinedMenuItem::hide_others(None),
        &PredefinedMenuItem::show_all(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::quit(Some(&format!("Quit {}", APP_TITLE))),
    ]);

    let new_window_item = MenuItem::new(
        "New Window",
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyN)),
    );
    let new_window_id = new_window_item.id().clone();

    let open_item = MenuItem::new(
        "Open…",
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyO)),
    );
    let open_id = open_item.id().clone();

    let save_item = MenuItem::new(
        "Save",
        true,
        Some(Accelerator::new(Some(Modifiers::SUPER), Code::KeyS)),
    );
    let save_id = save_item.id().clone();

    let save_as_item = MenuItem::new(
        "Save As…",
        true,
        Some(Accelerator::new(
            Some(Modifiers::SUPER | Modifiers::SHIFT),
            Code::KeyS,
        )),
    );
    let save_as_id = save_as_item.id().clone();

    let file_m = Submenu::new("File", true);
    let _ = file_m.append_items(&[
        &new_window_item,
        &PredefinedMenuItem::separator(),
        &open_item,
        &PredefinedMenuItem::separator(),
        &save_item,
        &save_as_item,
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::close_window(None),
        &PredefinedMenuItem::quit(None),
    ]);

    let edit_m = Submenu::new("Edit", true);
    let _ = edit_m.append_items(&[
        &PredefinedMenuItem::undo(None),
        &PredefinedMenuItem::redo(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::cut(None),
        &PredefinedMenuItem::copy(None),
        &PredefinedMenuItem::paste(None),
        &PredefinedMenuItem::select_all(None),
    ]);

    let _ = menu.append_items(&[&app_m, &file_m, &edit_m]);

    (
        menu,
        MenuIds {
            open: open_id,
            save: save_id,
            save_as: save_as_id,
            new_window: new_window_id,
        },
    )
}
