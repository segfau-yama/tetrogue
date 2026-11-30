//! Bevy の system。キー入力、ゲームの進行、ターミナルへの出力、初期化。
mod input;
mod output;
mod processor;
mod setup;

pub use input::{game_input_system, quit_input_system};
pub use output::output_system;
#[cfg(test)]
pub(in crate::adapter_bevy::cui_old) use output::screen;
pub use processor::{game_over_system, gravity_system, refill_system};
pub use setup::setup_system;
