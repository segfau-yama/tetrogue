//! プレイヤーの Entity(ランの間残る)と盤面の大きさ(`BoardSize`)、戦闘ごとの盤面と得点板の入れ直し、ブロックアウトの判定、盤面と敗北の描画(`view`)。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
