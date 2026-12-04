//! 得点板の Entity(`Scorer`。`ScoreBoard` と HUD(SCORE、LEVEL、LINES))。得点板の更新は、操作と固定の system(`mino/`)が行う。
pub mod component;
mod plugin;
pub mod view;

pub use plugin::Plugin;
