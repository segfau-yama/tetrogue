//! Bevy の system。描画の同期(`output`)、演出の生成(`effects`)、汎用の Component の動き(`animation`)。進行と入力は `core::systems`。
mod animation;
pub mod effects;
pub mod output;

pub use animation::{
    fade_system, lifetime_system, scale_system, smooth_system, trauma_system, velocity_system,
};
pub use effects::{
    Ghost, flash_system, ghost_system, line_system, particle_system, result_system,
    setup_effects_system, shake_system, trail_system,
};
pub use output::{
    Cell, Display, Field, GameOverCover, Look, ResultLog, ScoreText, board_system,
    game_over_system, mino_system, score_system, setup_system, spawn_system, ui_scale_system,
};
