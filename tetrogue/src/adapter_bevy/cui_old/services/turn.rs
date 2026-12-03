use super::CuiServices;
use crate::adapter_bevy::cui_old::models::{CuiBoard, CuiHold, CuiMino, CuiNext};
use crate::adapter_bevy::cui_old::legacy::traits::BoardService;
use crate::adapter_bevy::cui_old::legacy::traits::HoldService;
use crate::adapter_bevy::cui_old::legacy::traits::PlacementService;
use crate::adapter_bevy::cui_old::legacy::traits::SpawnService;

/// 操作中のミノを固定し、次のミノを出すまでを続けて行う。
/// 順番は、固定、ライン消去、ホールドの解除、次のミノの出現。
/// `mino` が置ける位置にあり、`next` が空でないときだけ呼ぶ。出したミノが置けるかは確かめない。
pub fn finish_turn(
    board: CuiBoard,
    hold: CuiHold,
    next: CuiNext,
    mino: &CuiMino,
) -> (CuiBoard, CuiHold, CuiNext, CuiMino) {
    let board = CuiServices::lock(board, mino).clear_lines();
    let hold = CuiServices::unlock_hold(hold);
    let (next, mino) = CuiServices::spawn(&board, next);
    (board, hold, next, mino)
}
