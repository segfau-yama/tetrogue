use crate::fixtures::{board, mino, rotated_mino};
use tetris_core::services::spin::SpinService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, MinoKind};
use tetrogue::game::core::services::spin::SpinRule;

/// T が (行 1、列 0) で、左右・下は壁と床、上は (1, 0) のブロックにふさがれる盤面。
fn closed() -> Board {
    board(&["...", "#..", "..."], 0)
}

#[test]
fn 回転の直後で動けなければスピン() {
    let t = rotated_mino(MinoKind::T, 1, 0, Direction::North);
    assert!(<SpinRule as SpinService>::check_spin(&t, &closed()));
}

#[test]
fn 回転の記録がなければスピンではない() {
    let t = mino(MinoKind::T, 1, 0, Direction::North);
    assert!(!<SpinRule as SpinService>::check_spin(&t, &closed()));
}

#[test]
fn 動ける向きがあればスピンではない() {
    let open = board(&["...", "...", "..."], 0);
    let t = rotated_mino(MinoKind::T, 1, 0, Direction::North);
    assert!(!<SpinRule as SpinService>::check_spin(&t, &open));
}

#[test]
fn すべてのミノを同じに扱う() {
    // O が 2x2 の盤面にぴったり入っていて、4方向とも動けない。
    let o = rotated_mino(MinoKind::O, 0, -1, Direction::North);
    assert!(<SpinRule as SpinService>::check_spin(
        &o,
        &Board::new(2, 2, 0)
    ));
}
