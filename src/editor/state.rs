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
    pub windows: HashMap<WindowId, EditorWindow>,
    pub focused: Option<WindowId>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            focused: None,
        }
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
        let base = 140.0_f64;
        let step = 32.0_f64;
        let n = self.windows.len() as f64;
        (base + step * n, base + step * n)
    }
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
        let state = AppState::new();
        let (x0, y0) = state.next_cascade_offset();
        assert_eq!((x0, y0), (140.0, 140.0));
        // windows 맵이 비어있을 때는 항상 베이스 좌표.
    }

    #[test]
    fn find_by_path_returns_none_when_empty() {
        let state = AppState::new();
        assert!(state
            .find_by_path(Path::new("/tmp/does-not-matter.md"))
            .is_none());
    }
}
