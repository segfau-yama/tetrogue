use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::gui::config::BoardConfig;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiGravity, GuiLockDown, GuiNext};
use crate::adapter_bevy::gui::services::GuiServices;
use crate::tetris_core::services::spawn::SpawnService;
use bevy::prelude::*;

/// 1人分の Entity を作り、`GuiBoard`・`GuiMino`・`GuiNext`・`GuiHold`・`GuiGravity`・`GuiShift`・`GuiSoftDrop`・`GuiLockDown`・`GuiRotationRule` を付ける。
/// `GuiHold`・`GuiShift`・`GuiSoftDrop`・`GuiStats` は `GuiMino` の `#[require]` で付くので、ここでは書かない。
pub fn setup_system(mut commands: Commands, config: Res<BoardConfig>) {
    let board = GuiBoard(Board::new(
        config.width,
        config.visible_rows,
        config.hidden_rows,
    ));
    let next = GuiServices::fill_next(GuiNext(Next::default()));
    let (next, mino) = GuiServices::spawn(&board, next);
    let lowest = mino.lowest_row();
    commands.spawn((
        board,
        mino,
        next,
        GuiGravity(Timer::from_seconds(
            config.gravity_seconds,
            TimerMode::Repeating,
        )),
        GuiLockDown::new(lowest, config.lock_reset_limit),
        config.rotation_rule,
    ));
}
