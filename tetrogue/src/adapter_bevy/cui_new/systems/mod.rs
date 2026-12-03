//! Bevy の system。キー入力、ゲームの進行、ターミナルへの出力、初期化。
mod input;
mod output;
mod processor;
mod setup;

pub use input::{
    hard_drop_pressed, hard_drop_system, hold_not_pressed, hold_pressed, hold_system,
    quit_input_system, rotate_system, shift_system, soft_drop_system,
};
pub use output::output_system;
#[cfg(test)]
pub(in crate::adapter_bevy::cui_new) use output::{changed, screen};
pub use processor::{game_over_system, gravity_system, lock_system, refill_system};
pub use setup::setup_system;
