//! Editor binary 전용 헬퍼 모음. `editor` feature가 켜진 빌드에서만 컴파일된다.
//!
//! 향후 다중 윈도우 지원을 위해 `state`, `menu`, `window` 하위 모듈로 분할된다.

pub mod menu;
pub mod state;
pub mod window;

pub use menu::{build_menu, MenuIds, APP_TITLE};
pub use state::{AppState, EditorWindow, OpenTarget};
pub use window::{spawn_window, OpenWhere, SpawnOptions, UserEvent};
