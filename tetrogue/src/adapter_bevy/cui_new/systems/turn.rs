use crate::adapter_bevy::cui_new::config::HandlingConfig;
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiHold, CuiLockDown, CuiMino, CuiNext, CuiShift,
};
use bevy::prelude::{DetectChangesMut, Mut};

/// ミノが出たあとの状態を書き戻し、左右の自動移動を止める(DCD)。接地後の猶予は新しく始める。
pub(super) fn apply_turn(
    board: &mut Mut<CuiBoard>,
    hold: &mut Mut<CuiHold>,
    next: &mut Mut<CuiNext>,
    mino: &mut Mut<CuiMino>,
    shift: &mut Mut<CuiShift>,
    lock_down: &mut Mut<CuiLockDown>,
    handling: &HandlingConfig,
    (new_board, new_hold, new_next, new_mino): (CuiBoard, CuiHold, CuiNext, CuiMino),
) {
    board.set_if_neq(new_board);
    hold.set_if_neq(new_hold);
    next.set_if_neq(new_next);
    let renewed = lock_down.renew(new_mino.lowest_row());
    mino.set_if_neq(new_mino);
    lock_down.set_if_neq(renewed);
    let cut = shift.cut(handling);
    shift.set_if_neq(cut);
}
