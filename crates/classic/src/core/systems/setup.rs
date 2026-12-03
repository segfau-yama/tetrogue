use crate::core::components::{Gravity, Shift, SoftDrop};
use crate::core::config::BoardConfig;
use crate::core::models::board::Board;
use crate::core::models::score_board::ScoreBoard;
use crate::core::services::BevySpawnService;
use bevy::prelude::*;
use tetris_core::services::spawn::SpawnService;

/// 1人分の Entity(`Board`・`ScoreBoard`・`Gravity`・`Shift`・`SoftDrop`)と、
/// ミノごとの Entity(`Mino` だけ)を作る。見た目は、各フロントエンドが `Mino` の追加に応じて付ける。
/// ミノは、`fill_next` で1巡分を補充して、1個を `next` で出す(操作中が1個、next が6個)。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    let board = Board::new(config.width, config.visible_rows, config.hidden_rows);
    let minos = BevySpawnService::next(BevySpawnService::fill_next(vec![]), &board);
    commands.spawn((
        board,
        ScoreBoard::default(),
        Gravity(Timer::from_seconds(
            config.gravity_seconds,
            TimerMode::Repeating,
        )),
        Shift::default(),
        SoftDrop::default(),
    ));
    for mino in minos {
        commands.spawn(mino);
    }
}
