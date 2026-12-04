//! 得点板の Entity(`Scorer`。`ScoreBoard` と HUD(SCORE、LEVEL、LINES))。得点板の更新は、操作と固定の system(`mino/`)が行う。点数表(`ScoreTable`)を変えるスコア強化のカードの定義と効果も、ここが持つ。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
