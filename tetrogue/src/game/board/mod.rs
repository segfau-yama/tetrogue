//! 戦闘ごとのプレイヤーの Entity(盤面、得点板、ルールの値)の作成、ブロックアウトの判定、盤面と敗北の描画(`view`)。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
