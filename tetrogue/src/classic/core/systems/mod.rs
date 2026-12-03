//! Bevy の system。キー入力、ゲームの進行、初期化。CUI / GUI 共通。
mod input;
mod processor;
mod setup;

pub use input::{
    hard_drop_pressed, hard_drop_system, hold_not_pressed, hold_pressed, hold_system,
    quit_input_system, rotate_system, shift_system, soft_drop_system,
};
pub use processor::{game_over_system, gravity_system, lock_system, refill_system};
pub use setup::setup_system;
