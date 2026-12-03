//! Bevy の system だけを置く(部品は `components/`)。起動時の組み立て(`setup`)、描画の同期(`output`)、
//! 演出の生成(`effects`)、汎用の Component の動き(`animation`)。進行と入力は `core::systems`。
mod animation;
pub mod effects;
mod output;
mod setup;
mod stats;

pub use animation::{
    fade_system, lifetime_system, scale_system, smooth_system, trauma_system, velocity_system,
};
pub use effects::{
    flash_system, ghost_system, line_system, particle_system, result_system, shake_system,
    trail_system,
};
pub use output::{
    board_system, game_over_system, mino_system, score_system, spawn_system, stats_text_system,
    ui_scale_system,
};
pub use setup::{
    background_setup_system, camera_setup_system, field_setup_system, ghost_setup_system,
    hud_setup_system, panel_setup_system, stats_setup_system, textures_setup_system,
};
pub use stats::stats_system;
