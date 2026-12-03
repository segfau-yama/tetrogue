use crate::adapter_bevy::gui::config::HandlingConfig;
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiGameOver, GuiHold, GuiLockDown, GuiLocked, GuiMino, GuiNext, GuiScore, GuiShift,
    GuiStats,
};
use crate::adapter_bevy::gui::services::FinishedTurn;
use bevy::ecs::query::QueryData;
use bevy::prelude::{Commands, DetectChangesMut, Entity, MessageWriter};

/// ターンを進める system が読み書きする Component。
#[derive(QueryData)]
#[query_data(mutable)]
pub struct TurnQuery {
    pub entity: Entity,
    pub board: &'static mut GuiBoard,
    pub mino: &'static mut GuiMino,
    pub next: &'static mut GuiNext,
    pub hold: &'static mut GuiHold,
    pub shift: &'static mut GuiShift,
    pub lock_down: &'static mut GuiLockDown,
    pub stats: &'static mut GuiStats,
    pub score: &'static mut GuiScore,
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

/// `finish_turn` の結果を書き戻す。ミノが固定される1回につき1度だけ呼ぶ
/// (ハードドロップと、接地後の固定。ホールドでは呼ばない)。
/// ミノ数を1、ライン数を消える行の数だけ増やし、スコアを書き戻し、結果を入れた演出用の通知 `GuiLocked` を1つ出す。
/// ロックアウトなら `GuiGameOver` を付ける。`from` は、固定された更新の最初のミノ、`landed` は固定したミノ。
pub(super) fn apply_finished(
    turn: &mut TurnQueryItem<'_, '_>,
    commands: &mut Commands,
    locked: &mut MessageWriter<GuiLocked>,
    handling: &HandlingConfig,
    from: &GuiMino,
    landed: &GuiMino,
    hard_drop: bool,
    finished: FinishedTurn,
) {
    let counted = turn.stats.locked(finished.rows.len());
    turn.stats.set_if_neq(counted);
    turn.score.set_if_neq(finished.score);
    locked.write(GuiLocked {
        from: *from,
        landed: *landed,
        hard_drop,
        cells: finished.cells,
        rows: finished.rows,
        result: finished.result,
    });
    if finished.lock_out {
        commands.entity(turn.entity).insert(GuiGameOver);
    }
    apply_turn(
        turn,
        handling,
        (finished.board, finished.hold, finished.next, finished.mino),
    );
}
