//! Bevy の system。起動時の作成、盤面・ミノ・得点・ゲームオーバーの反映(`output`)、動き(`animation`)。進行と入力は `core::systems`。
mod animation;
mod output;

pub use animation::smooth_system;
pub use output::{
    Cell, Display, Field, GameOverCover, ScoreText, board_system, game_over_system, mino_system,
    score_system, setup_system, spawn_system, ui_scale_system,
};
