use super::GuiServices;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiHold, GuiMino, GuiNext};
use crate::tetris_core::models::board::BoardService;
use crate::tetris_core::services::hold::HoldService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spawn::SpawnService;

/// 操作中のミノを固定し、次のミノを出すまでを続けて行う。
/// 順番は、固定、ライン消去、ホールドの解除、次のミノの出現。
/// `mino` が置ける位置にあり、`next` が空でないときだけ呼ぶ。出したミノが置けるかは確かめない。
pub fn finish_turn(
    board: GuiBoard,
    hold: GuiHold,
    next: GuiNext,
    mino: &GuiMino,
) -> (GuiBoard, GuiHold, GuiNext, GuiMino) {
    let board = GuiServices::lock(board, mino).clear_lines();
    let hold = GuiServices::unlock_hold(hold);
    let (next, mino) = GuiServices::spawn(&board, next);
    (board, hold, next, mino)
}
