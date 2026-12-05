//! ホールドの操作(`hold_system`)と、固定のあとのロック解除(`unlock_system`)、HOLD の枠とホールド中のミノの描画(`view`)。
//! ホールドできることを表す印(`Hold`)と保管中の役割の印(`Stored`・`HoldLocked`)は、ここの Component。
pub mod component;
mod plugin;
pub mod system;
pub mod view;

pub use plugin::Plugin;
