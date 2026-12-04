//! ホールドの操作(`hold_system`)と、固定のあとのロック解除、HOLD の枠とホールド中のミノの描画(`view`)。
//! ホールドできるか(`HoldEnabled`)は、ここの Component。ホールドのルールは `core` の `HoldSwap`。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
