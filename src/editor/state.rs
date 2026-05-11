//! 다중 윈도우 상태 레지스트리.
//!
//! `AppState`는 활성 윈도우들의 핵심 상태(`EditorWindow`)를 `WindowId`로
//! 인덱싱한 맵으로 유지한다. 이벤트 루프 내부에서만 접근하므로
//! Send/Sync 경계를 넘지 않는다.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use tao::window::{Window, WindowId};
use wry::WebView;

/// 한 윈도우당 가지는 편집 상태.
pub struct EditorWindow {
    pub window: Window,
    pub webview: WebView,
    pub current_path: Option<PathBuf>,
}

/// 파일을 열 때 어느 윈도우에 띄울지에 대한 요청.
#[derive(Debug, Clone, Copy)]
pub enum OpenTarget {
    /// 현재 포커스된 윈도우(없으면 새 윈도우).
    Focused,
    /// 항상 새 윈도우.
    New,
    /// 특정 윈도우(드래그앤드롭 등).
    Specific(WindowId),
}

/// 다중 윈도우 전체 상태.
pub struct AppState {
    windows: HashMap<WindowId, EditorWindow>,
    focused: Option<WindowId>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            focused: None,
        }
    }

    pub fn insert(&mut self, id: WindowId, window: EditorWindow) {
        self.windows.insert(id, window);
        self.focused = Some(id);
    }

    /// Remove a window. If it was the focused one, pick any remaining window
    /// as the new focus (or None if empty).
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

    pub fn get(&self, id: &WindowId) -> Option<&EditorWindow> {
        self.windows.get(id)
    }

    pub fn get_mut(&mut self, id: &WindowId) -> Option<&mut EditorWindow> {
        self.windows.get_mut(id)
    }

    /// 동일 파일을 이미 열고 있는 윈도우의 ID를 반환한다(있다면).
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

    /// 다음 신규 윈도우 위치(겹침 방지용 cascade 오프셋).
    pub fn next_cascade_offset(&self) -> (f64, f64) {
        offset_for_n(self.windows.len())
    }
}

fn offset_for_n(n: usize) -> (f64, f64) {
    let base = 140.0_f64;
    let step = 32.0_f64;
    let n = n as f64;
    (base + step * n, base + step * n)
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// 두 경로가 동일 파일을 가리키는지 비교. canonicalize가 실패하면 원본 경로로 비교한다.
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
        assert_eq!(offset_for_n(0), (140.0, 140.0));
        assert_eq!(offset_for_n(1), (172.0, 172.0));
        assert_eq!(offset_for_n(2), (204.0, 204.0));
    }

    #[test]
    fn find_by_path_returns_none_when_empty() {
        let state = AppState::new();
        assert!(state
            .find_by_path(Path::new("/tmp/does-not-matter.md"))
            .is_none());
    }
}
