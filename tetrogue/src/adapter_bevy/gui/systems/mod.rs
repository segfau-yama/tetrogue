//! Bevy の system。起動時の作成、盤面・ミノ・得点・ゲームオーバーの反映(`output`)、動き(`animation`)。進行と入力は `core::systems`。
mod animation;
mod output;

pub use animation::smooth_system;
pub use output::{
    CELL, Cell, DIM, Display, Field, GameOverCover, MINI_CELL, ScoreText, Z_ACTIVE, board_system,
    cell_center, design_size, game_over_system, hold_slot, mino_system, next_slot, score_system,
    setup_system, spawn_system, ui_scale_system,
};
