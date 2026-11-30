use crate::adapter_bevy::core::services::{BevyScoreService, BevySpinService};
use crate::adapter_bevy::gui::config::HandlingConfig;
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiChain, GuiHold, GuiLockDown, GuiLocked, GuiMino, GuiNext, GuiOperation, GuiScore,
    GuiShift, GuiStats,
};
use crate::adapter_bevy::gui::services::GuiServices;
use crate::adapter_bevy::gui::services::lock_result;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::score::ScoreService;
use crate::tetris_core::services::spin::SpinService;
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
    pub score: &'static mut GuiScore,
    pub chain: &'static mut GuiChain,
    pub operation: &'static mut GuiOperation,
}

/// ミノが出たあとの状態を書き戻し、左右の自動移動を止める(DCD)。接地後の猶予は新しく始める。
/// 最後の操作の記録も消す(新しいミノの出現とホールドでは、T-Spin の記録を引き継がない)。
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
    turn.operation.set_if_neq(GuiOperation::default());
}

/// `mino` を固定する直前に呼び、判定と加点を1回だけ行う。ミノ数を1、ライン数を消える行の数だけ増やし、
/// スコアと連続の状態(Back-to-Back・REN)を書き戻し、結果を入れた演出用の通知 `GuiLocked` を1つ出す。
/// ミノが固定される1回につき1度だけ呼ぶ(ハードドロップと、接地後の固定。ホールドでは呼ばない)。
/// `mino` は置ける位置にあるときだけ渡す。`from` は、固定された更新の最初のミノ。
/// 最後の操作は、`from` から `mino` に動いていれば消えたものとして、T-Spin を判定する(盤面は固定する前のもの)。
/// ハードドロップの点は、ここで加える。ソフトドロップの点は、落としたときに呼び出し側が加える。
pub(super) fn count_lock(
    turn: &mut TurnQueryItem<'_, '_>,
    locked: &mut MessageWriter<GuiLocked>,
    from: &GuiMino,
    mino: &GuiMino,
    hard_drop: bool,
) {
    let (cells, rows) = lock_result(&turn.board, mino);
    // 点数と Perfect Clear の判定には、固定したあと、ライン消去の前の盤面を使う。
    let locked_board = GuiServices::lock(turn.board.clone(), mino);
    let operation = BevySpinService::moved(turn.operation.0, from, mino);
    let spin = BevySpinService::judge(&turn.board, mino, &operation);
    let score = if hard_drop {
        BevyScoreService::hard_drop(turn.score.0, from, mino)
    } else {
        turn.score.0
    };
    let (score, chain, result) = BevyScoreService::lock(score, turn.chain.0, &locked_board, &spin);
    turn.score.set_if_neq(GuiScore(score));
    turn.chain.set_if_neq(GuiChain(chain));
    let counted = turn.stats.locked(rows.len());
    turn.stats.set_if_neq(counted);
    locked.write(GuiLocked {
        from: *from,
        landed: *mino,
        hard_drop,
        cells,
        rows,
        result,
    });
}
