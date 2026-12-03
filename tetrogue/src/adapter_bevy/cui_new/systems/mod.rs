//! Bevy の system。ターミナルへの出力と、`Mino` に `Display` を付ける。進行と入力は `core::systems`。
mod display;
mod output;

pub use display::display_system;
pub use output::output_system;
#[cfg(test)]
pub(in crate::adapter_bevy::cui_new) use output::{changed, screen};
