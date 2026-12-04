//! 戦闘ごとの盤面の Entity(`Field`。`Board`、敗北の `Defeated`、盤面と敗北の見た目)、色の印(`Colored`)、ブロックアウトの判定。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
