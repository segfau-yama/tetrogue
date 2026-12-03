use super::GuiServices;
use super::stats::{cleared_rows, locked_cells};
use crate::adapter_bevy::core::models::mino::Index;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiHold, GuiMino, GuiNext, GuiScore, LockResult};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::game_over::GameOverService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spin::SpinService;

/// `finish_turn` の結果。固定したあとの状態と、演出に使う固定の結果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinishedTurn {
    pub board: GuiBoard,
    pub hold: GuiHold,
    pub next: GuiNext,
    /// 次に出た操作中のミノ。置けるかは確かめない。
    pub mino: GuiMino,
    pub score: GuiScore,
    /// 固定したミノが、すべて表示領域より上にあるとき真(ロックアウト)。
    pub lock_out: bool,
    /// 固定したマス(隠し行も含む)。
    pub cells: Vec<Index>,
    /// 消えた行の、消去前の盤面での番号(隠し行も数える)。上から順。
    pub rows: Vec<usize>,
    pub result: LockResult,
}

/// 操作中のミノを固定し、次のミノを出すまでを続けて行う。ロックダウンは確定したものとして固定する。
/// 順番は、スピンの判定、固定、ロックアウトの判定、ライン消去と加点、ホールドの解除、Next の補充、次のミノの出現。
/// `mino` が置ける位置にあるときだけ呼ぶ。出したミノが置けるかは確かめない。
/// `score` には、ドロップの点を加えた得点板を渡す。
pub fn finish_turn(
    board: &GuiBoard,
    hold: GuiHold,
    next: GuiNext,
    mino: &GuiMino,
    score: GuiScore,
) -> FinishedTurn {
    let mino = GuiMino::lock_down(*mino);
    let spin = GuiServices::check_spin(&mino, board);
    let locked =
        GuiServices::lock(&mino, board.clone()).expect("ロックダウンを確定したので固定できる");
    let lock_out = GuiServices::check_lock_out(&mino, &locked);
    let rows = cleared_rows(&locked);
    let (board, new_score) = GuiServices::clear(locked, score, spin);
    let hold = GuiServices::unlock_hold(hold);
    let (next, new_mino) = GuiServices::spawn(GuiServices::fill_next(next));
    FinishedTurn {
        board,
        hold,
        next,
        mino: new_mino.expect("Next を補ったので次のミノがある"),
        score: new_score,
        lock_out,
        cells: locked_cells(&mino),
        rows,
        result: LockResult::new(&score.0, &new_score.0),
    }
}
