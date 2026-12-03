//! HUD(SCORE、LEVEL、LINES)の描画。得点板(`ScoreBoard`)の更新は、操作と固定の system(`mino/`)が行う。
pub mod component;
mod plugin;
pub mod view;

pub use plugin::Plugin;
