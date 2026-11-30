use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::cui_new::config::BoardConfig;
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGravity, CuiHold, CuiLockDown, CuiNext, CuiShift, CuiSoftDrop,
};
use crate::adapter_bevy::cui_new::services::CuiServices;
use crate::tetris_core::services::spawn::SpawnService;
use bevy::prelude::*;

/// 1人分の Entity を作り、`CuiBoard`・`CuiMino`・`CuiNext`・`CuiHold`・`CuiGravity`・`CuiShift`・`CuiSoftDrop`・`CuiLockDown`・`CuiRotationRule` を付ける。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    let board = CuiBoard(Board::new(
        config.width,
        config.visible_rows,
        config.hidden_rows,
    ));
    let next = CuiServices::fill_next(CuiNext(Next::default()));
    let (next, mino) = CuiServices::spawn(&board, next);
    let lowest = mino.lowest_row();
    commands.spawn((
        board,
        mino,
        next,
        CuiHold(Hold::default()),
        CuiGravity(Timer::from_seconds(
            config.gravity_seconds,
            TimerMode::Repeating,
        )),
        CuiShift::default(),
        CuiSoftDrop::default(),
        CuiLockDown::new(lowest, config.lock_reset_limit),
        config.rotation_rule,
    ));
}
