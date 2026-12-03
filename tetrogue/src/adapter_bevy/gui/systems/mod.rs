//! Bevy の system。カメラ、`Mino` に `Display` を付ける、盤面などの描画。進行と入力は `core::systems`。
mod output;

pub use output::{Display, camera_system, display_system, output_system};
