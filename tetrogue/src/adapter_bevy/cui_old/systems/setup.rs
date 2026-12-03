use crate::adapter_bevy::cui_old::legacy::models::board::Board;
use crate::adapter_bevy::cui_old::legacy::models::hold::Hold;
use crate::adapter_bevy::cui_old::legacy::models::next::Next;
use crate::adapter_bevy::cui_old::config::BoardConfig;
use crate::adapter_bevy::cui_old::models::{CuiBoard, CuiGravity, CuiHold, CuiNext};
use crate::adapter_bevy::cui_old::services::CuiServices;
use crate::adapter_bevy::cui_old::legacy::traits::SpawnService;
use bevy::prelude::*;

/// 1人分の Entity を作り、`CuiBoard`・`CuiMino`・`CuiNext`・`CuiHold`・`CuiGravity` を付ける。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    let board = CuiBoard(Board::new(
        config.width,
        config.visible_rows,
        config.hidden_rows,
    ));
    let next = CuiServices::fill_next(CuiNext(Next::default()));
    let (next, mino) = CuiServices::spawn(&board, next);
    commands.spawn((
        board,
        mino,
        next,
        CuiHold(Hold::default()),
        CuiGravity(Timer::from_seconds(
            config.gravity_seconds,
            TimerMode::Repeating,
        )),
    ));
}
