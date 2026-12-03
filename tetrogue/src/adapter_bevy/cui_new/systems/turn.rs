use crate::adapter_bevy::cui_new::config::HandlingConfig;
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGameOver, CuiHold, CuiLockDown, CuiMino, CuiNext, CuiScoreBoard, CuiShift,
};
use crate::adapter_bevy::cui_new::services::Turn;
use bevy::ecs::query::QueryData;
use bevy::prelude::{Commands, DetectChangesMut, Entity};

/// ターンを進める system が読み書きする Component。
#[derive(QueryData)]
#[query_data(mutable)]
pub struct TurnQuery {
    pub entity: Entity,
    pub board: &'static mut CuiBoard,
    pub score_board: &'static mut CuiScoreBoard,
    pub mino: &'static mut CuiMino,
    pub next: &'static mut CuiNext,
    pub hold: &'static mut CuiHold,
    pub shift: &'static mut CuiShift,
    pub lock_down: &'static mut CuiLockDown,
}

/// ミノが出たあとの状態を書き戻し、左右の自動移動を止める(DCD)。接地後の猶予は新しく始める。
/// ロックアウトしたときは、`CuiGameOver` を付ける。
pub(super) fn apply_turn(
    turn: &mut TurnQueryItem<'_, '_>,
    handling: &HandlingConfig,
    commands: &mut Commands,
    new_turn: Turn,
) {
    turn.board.set_if_neq(new_turn.board);
    turn.score_board.set_if_neq(new_turn.score_board);
    turn.hold.set_if_neq(new_turn.hold);
    turn.next.set_if_neq(new_turn.next);
    let renewed = turn.lock_down.renew(new_turn.mino.lowest_row());
    turn.mino.set_if_neq(new_turn.mino);
    turn.lock_down.set_if_neq(renewed);
    let cut = turn.shift.cut(handling);
    turn.shift.set_if_neq(cut);
    if new_turn.locked_out {
        commands.entity(turn.entity).insert(CuiGameOver);
    }
}
