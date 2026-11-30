use crate::adapter_bevy::gui::config::HandlingConfig;
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiHold, GuiLockDown, GuiLocked, GuiMino, GuiNext, GuiShift, GuiStats,
};
use crate::adapter_bevy::gui::services::lock_result;
use bevy::ecs::query::QueryData;
use bevy::prelude::{DetectChangesMut, MessageWriter};

/// ターンを進める system が読み書きする Component。
#[derive(QueryData)]
#[query_data(mutable)]
pub struct TurnQuery {
    pub board: &'static mut GuiBoard,
    pub mino: &'static mut GuiMino,
    pub next: &'static mut GuiNext,
    pub hold: &'static mut GuiHold,
    pub shift: &'static mut GuiShift,
    pub lock_down: &'static mut GuiLockDown,
    pub stats: &'static mut GuiStats,
}

/// ミノが出たあとの状態を書き戻し、左右の自動移動を止める(DCD)。接地後の猶予は新しく始める。
pub(super) fn apply_turn(
    turn: &mut TurnQueryItem<'_, '_>,
    handling: &HandlingConfig,
    (new_board, new_hold, new_next, new_mino): (GuiBoard, GuiHold, GuiNext, GuiMino),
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

/// `mino` を固定する直前に呼び、ミノ数を1、ライン数を消える行の数だけ増やし、演出用の通知 `GuiLocked` を1つ出す。
/// ミノが固定される1回につき1度だけ呼ぶ(ハードドロップと、接地後の固定。ホールドでは呼ばない)。
/// `mino` は置ける位置にあるときだけ渡す。`from` は、固定された更新の最初のミノ。
pub(super) fn count_lock(
    turn: &mut TurnQueryItem<'_, '_>,
    locked: &mut MessageWriter<GuiLocked>,
    from: &GuiMino,
    mino: &GuiMino,
    hard_drop: bool,
) {
    let (cells, rows) = lock_result(&turn.board, mino);
    let counted = turn.stats.locked(rows.len());
    turn.stats.set_if_neq(counted);
    locked.write(GuiLocked {
        from: *from,
        landed: *mino,
        hard_drop,
        cells,
        rows,
    });
}
