use crate::adapter_bevy::cui_new::config::BoardConfig;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiGravity, CuiLockDown};
use crate::adapter_bevy::cui_new::services::{CuiServices, split};
use crate::adapter_bevy::core::models::board::Board;
use crate::tetris_core::services::spawn::SpawnService;
use bevy::prelude::*;

/// 1人分の Entity を作り、`CuiBoard`・`CuiMino`・`CuiNext`・`CuiHold`・`CuiScoreBoard`・`CuiGravity`・`CuiShift`・`CuiSoftDrop`・`CuiLockDown`・`CuiRotationRule` を付ける。
/// `CuiHold`・`CuiScoreBoard`・`CuiShift`・`CuiSoftDrop` は `CuiMino` の `#[require]` で付くので、ここでは書かない。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    let board = CuiBoard(Board::new(
        config.width,
        config.visible_rows,
        config.hidden_rows,
    ));
    let (mino, next, _) = split(CuiServices::next(CuiServices::fill_next(vec![])));
    // 7個を補充して1個出すので、操作中のミノは必ずある。
    let mino = mino.expect("fill_next で補充したので、次のミノがある");
    let lowest = mino.lowest_row();
    commands.spawn((
        board,
        mino,
        next,
        CuiGravity(Timer::from_seconds(
            config.gravity_seconds,
            TimerMode::Repeating,
        )),
        CuiLockDown::new(lowest, config.lock_reset_limit),
        config.rotation_rule,
    ));
}
