#[cfg(test)]
use super::GuiServices;
use crate::adapter_bevy::core::models::board::Cell;
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::Index;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiMino};
#[cfg(test)]
use crate::tetris_core::models::mino::MinoModel;
#[cfg(test)]
use crate::tetris_core::services::placement::PlacementService;

/// 固定したミノが占めるマス(盤面の行・列。隠し行も含む)。
/// 固定の演出で、どのマスにブロックができたかを知るために使う。
pub fn locked_cells(mino: &GuiMino) -> Vec<Index> {
    mino.cells()
}

/// ミノを固定した直後(ライン消去の前)の盤面で、揃っている行の番号。上から順。
/// 番号は `Board::cells` の添字で、隠し行も数える。`clear_line` が消す行と同じ。
/// 固定の演出で、どの行が消えたかを知るために使う。消えた数は `.len()`。
pub fn cleared_rows(locked: &GuiBoard) -> Vec<usize> {
    locked
        .cells
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.contains(&Complex::from(Cell::Empty)))
        .map(|(row, _)| row)
        .collect()
}

/// `mino` を固定したときの、(固定したミノのマス、揃って消える行の番号)。`board` は固定する前の盤面。
/// `mino` は置ける位置にあるときだけ渡す。ロックダウンは確定したものとして固定する。
/// 統計と、固定の演出が同じ結果を使うための関数。
#[cfg(test)]
pub fn lock_result(board: &GuiBoard, mino: &GuiMino) -> (Vec<Index>, Vec<usize>) {
    let locked = GuiServices::lock(&GuiMino::lock_down(*mino), board.clone())
        .expect("ロックダウンを確定したので固定できる");
    (locked_cells(mino), cleared_rows(&locked))
}
