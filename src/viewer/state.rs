//! 다중 윈도우 상태 레지스트리.
//!
//! `ViewerState`는 활성 윈도우들의 핵심 상태(`ViewerWindow`)를 `WindowId`로
//! 인덱싱한 맵으로 유지한다. 이벤트 루프 내부에서만 접근하므로 Send/Sync
//! 경계를 넘지 않는다.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use tao::window::{Window, WindowId};
use wry::WebView;

/// 한 윈도우당 가지는 뷰어 상태(에디터와 달리 가변 편집 상태가 없다).
pub struct ViewerWindow {
    pub window: Window,
    pub webview: WebView,
    pub current_path: Option<PathBuf>,
}

pub struct ViewerState {
    windows: HashMap<WindowId, ViewerWindow>,
    focused: Option<WindowId>,
}

impl ViewerState {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            focused: None,
        }
    }

    pub fn insert(&mut self, id: WindowId, window: ViewerWindow) {
        self.windows.insert(id, window);
        self.focused = Some(id);
    }

    pub fn remove(&mut self, id: &WindowId) {
        self.windows.remove(id);
        if self.focused == Some(*id) {
            self.focused = self.windows.keys().next().copied();
        }
    }

    pub fn focus(&mut self, id: WindowId) {
        if self.windows.contains_key(&id) {
            self.focused = Some(id);
        }
    }

    pub fn focused(&self) -> Option<WindowId> {
        self.focused
    }

    pub fn is_empty(&self) -> bool {
        self.windows.is_empty()
    }

    pub fn get(&self, id: &WindowId) -> Option<&ViewerWindow> {
        self.windows.get(id)
    }

    pub fn get_mut(&mut self, id: &WindowId) -> Option<&mut ViewerWindow> {
        self.windows.get_mut(id)
    }

    pub fn find_by_path(&self, path: &Path) -> Option<WindowId> {
        self.windows
            .iter()
            .find(|(_, w)| {
                w.current_path
                    .as_deref()
                    .map(|p| same_file(p, path))
                    .unwrap_or(false)
            })
            .map(|(id, _)| *id)
    }

    pub fn next_cascade_offset(&self) -> (f64, f64) {
        offset_for_n(self.windows.len())
    }
}

impl Default for ViewerState {
    fn default() -> Self {
        Self::new()
    }
}

fn offset_for_n(n: usize) -> (f64, f64) {
    let base = 120.0_f64;
    let step = 32.0_f64;
    let n = n as f64;
    (base + step * n, base + step * n)
}

fn same_file(a: &Path, b: &Path) -> bool {
    let canon_a = a.canonicalize().unwrap_or_else(|_| a.to_path_buf());
    let canon_b = b.canonicalize().unwrap_or_else(|_| b.to_path_buf());
    canon_a == canon_b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cascade_offset_increases_per_window() {
        assert_eq!(offset_for_n(0), (120.0, 120.0));
        assert_eq!(offset_for_n(1), (152.0, 152.0));
        assert_eq!(offset_for_n(2), (184.0, 184.0));
    }

    #[test]
    fn find_by_path_returns_none_when_empty() {
        let state = ViewerState::new();
        assert!(state.find_by_path(Path::new("/tmp/does-not-matter.md")).is_none());
    }
}
