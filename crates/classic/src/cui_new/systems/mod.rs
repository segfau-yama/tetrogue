//! Bevy の system。`Mino` に `Display` を付ける system と、ターミナルへの出力。進行と入力は `core::systems`。
mod output;

pub use output::{Display, display_system, output_system};
#[cfg(test)]
pub(in crate::cui_new) use output::{changed, screen};
