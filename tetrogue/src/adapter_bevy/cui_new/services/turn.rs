use super::CuiServices;
use super::minos::{join, split};
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiHold, CuiMino, CuiNext, CuiScoreBoard};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::game_over::GameOverService;
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spawn::SpawnService;
use crate::tetris_core::services::spin::SpinService;

/// ミノを出したあとのゲームの状態。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub board: CuiBoard,
    pub score_board: CuiScoreBoard,
    pub hold: CuiHold,
    pub next: CuiNext,
    pub mino: CuiMino,
    /// 固定したミノが、すべて表示領域より上にあった(ロックアウト)。
    pub locked_out: bool,
}

/// 操作中のミノを固定し、次のミノを出すまでを続けて行う。
/// 順番は、スピンの判定、固定、ロックアウトの判定、ライン消去、ホールドの解除、Next の補充、次のミノの出現。
/// 固定は、ロックダウンを確定させた(`lock_down`)ミノで行う。
/// `mino` が置ける位置にあるときだけ呼ぶ。出したミノが置けるか(ブロックアウト)は確かめない。
pub fn finish_turn(
    board: CuiBoard,
    score_board: CuiScoreBoard,
    hold: CuiHold,
    next: CuiNext,
    mino: &CuiMino,
) -> Turn {
    let spin = CuiServices::check_spin(mino, &board);
    let confirmed = CuiMino::lock_down(*mino);
    let Some(locked) = CuiServices::lock(&confirmed, board.clone()) else {
        return Turn {
            board,
            score_board,
            hold,
            next,
            mino: *mino,
            locked_out: false,
        };
    };
    let locked_out = CuiServices::check_lock_out(&confirmed, &locked);
    let (board, score_board) = CuiServices::clear(locked, score_board, spin);
    let minos = CuiServices::next(CuiServices::fill_next(CuiServices::unlock_hold(join(
        None, &next, &hold,
    ))));
    let (spawned, next, hold) = split(minos);
    Turn {
        board,
        score_board,
        hold,
        next,
        // 次のミノがなければ、固定したミノを残し、`game_over_system` に任せる。
        mino: spawned.unwrap_or(confirmed),
        locked_out,
    }
}
