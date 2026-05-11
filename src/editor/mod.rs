//! Editor binary 전용 헬퍼 모음. `editor` feature가 켜진 빌드에서만 컴파일된다.
//!
//! 향후 다중 윈도우 지원을 위해 `state`, `menu`, `window` 하위 모듈로 분할된다.

pub mod menu;
pub mod state;
pub mod window;

// pub use re-exports will be added in Tasks 2-4 once symbols exist.
