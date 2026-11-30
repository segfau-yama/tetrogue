//! Bevy の system。キー入力、ゲームの進行、初期化、描画。
mod effect_view;
mod input;
mod processor;
mod result_view;
mod setup;
mod text_view;
mod turn;
mod view;

pub use effect_view::{
    board_shake_system, clear_text_animate_system, effect_animate_system, lock_effect_system,
    slide_view_system,
};
pub use input::{
    hard_drop_pressed, hard_drop_system, hold_not_pressed, hold_pressed, hold_system,
    quit_input_system, rotate_system, shift_system, soft_drop_system,
};
pub use processor::{game_over_system, gravity_system, refill_system, stats_time_system};
pub use result_view::{perfect_clear_animate_system, ren_view_system, result_text_animate_system};
pub use setup::setup_system;
pub use text_view::{score_view_system, setup_text_view_system, stats_view_system};
pub use view::{
    game_over_view_system, hold_view_system, locked_view_system, mino_view_system,
    next_view_system, setup_view_system,
};
