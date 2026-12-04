//! 戦闘ごとの盤面の Entity(`Field`。`Board`、敗北の `Defeated`、盤面と敗北の見た目)、プレイヤーの盤面のルール(`MinoColors`)、ブロックアウトの判定。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
