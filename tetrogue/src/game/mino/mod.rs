//! 操作の Entity(`Controller`)と、ミノの操作(左右移動と自動移動、ソフトドロップ、ハードドロップ、回転)、重力、固定、操作中のミノとゴーストの描画(`view`)。
//! ロックダウンの値(`LockDownRule`)は、ここの Component。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
