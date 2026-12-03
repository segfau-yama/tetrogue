use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::core::services::BevySpawnService;
use crate::adapter_bevy::cui_new::config::BoardConfig;
use crate::adapter_bevy::cui_new::models::{CuiGravity, CuiShift, CuiSoftDrop, Display};
use crate::tetris_core::services::spawn::SpawnService;
use bevy::prelude::*;

/// 1人分の Entity(`Board`・`ScoreBoard`・`CuiGravity`・`CuiShift`・`CuiSoftDrop`)と、
/// ミノごとの Entity(`Mino`・`Display`)を作る。
/// ミノは、`fill_next` で1巡分を補充して、1個を `next` で出す(操作中が1個、next が6個)。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    commands.spawn((
        Board::new(config.width, config.visible_rows, config.hidden_rows),
        ScoreBoard::default(),
        CuiGravity(Timer::from_seconds(
            config.gravity_seconds,
            TimerMode::Repeating,
        )),
        CuiShift::default(),
        CuiSoftDrop::default(),
    ));
    for mino in BevySpawnService::next(BevySpawnService::fill_next(vec![])) {
        commands.spawn((mino, Display::from(mino.kind())));
    }
}
