use crate::adapter_bevy::cui_new::config::HandlingConfig;
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiHold, CuiLockDown, CuiMino, CuiNext, CuiShift,
};
use bevy::ecs::query::QueryData;
use bevy::prelude::DetectChangesMut;

/// ターンを進める system が読み書きする Component。
#[derive(QueryData)]
#[query_data(mutable)]
pub struct TurnQuery {
    pub board: &'static mut CuiBoard,
    pub mino: &'static mut CuiMino,
    pub next: &'static mut CuiNext,
    pub hold: &'static mut CuiHold,
    pub shift: &'static mut CuiShift,
    pub lock_down: &'static mut CuiLockDown,
}

/// ミノが出たあとの状態を書き戻し、左右の自動移動を止める(DCD)。接地後の猶予は新しく始める。
pub(super) fn apply_turn(
    turn: &mut TurnQueryItem<'_, '_>,
    handling: &HandlingConfig,
    (new_board, new_hold, new_next, new_mino): (CuiBoard, CuiHold, CuiNext, CuiMino),
) {
    turn.board.set_if_neq(new_board);
    turn.hold.set_if_neq(new_hold);
    turn.next.set_if_neq(new_next);
    let renewed = turn.lock_down.renew(new_mino.lowest_row());
    turn.mino.set_if_neq(new_mino);
    turn.lock_down.set_if_neq(renewed);
    let cut = turn.shift.cut(handling);
    turn.shift.set_if_neq(cut);
}
