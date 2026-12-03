use super::fixtures::{facing, mino_at};
use super::fixtures::{held, next};
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::{Direction, Mino, MinoKind};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiCell, CuiHold, CuiMino, CuiMinoKind, CuiNext, CuiScoreBoard,
};
use crate::tetris_core::models::board::BoardModel;
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::models::score_board::ScoreBoardModel;
use num_complex::Complex;
use std::time::Duration;

fn mino() -> Mino {
    facing(MinoKind::T, 3, 4, Direction::East)
}

#[test]
fn mino_kind_is_one_letter() {
    let letters = MinoKind::ALL.map(|kind| CuiMinoKind(kind).to_string());
    assert_eq!(letters, ["I", "O", "T", "S", "Z", "J", "L"]);
}

#[test]
fn cell_is_dot_or_kind_letter() {
    assert_eq!(CuiCell::Empty.to_string(), ".");
    assert_eq!(CuiCell::Mino(MinoKind::S).to_string(), "S");
    assert_eq!(CuiCell::Garbage.to_string(), "#");
}

#[test]
fn cell_is_converted_from_board_cell() {
    assert_eq!(CuiCell::from(Complex::new(0, 0)), CuiCell::Empty);
    assert_eq!(CuiCell::from(Complex::new(GARBAGE, 0)), CuiCell::Garbage);
    for kind in MinoKind::ALL {
        assert_eq!(
            CuiCell::from(Complex::new(kind.id(), 0)),
            CuiCell::Mino(kind)
        );
    }
}

#[test]
fn mino_operations_match_core() {
    let m = mino();
    assert_eq!(
        CuiMino::left_shift(CuiMino(m)),
        CuiMino(Mino::left_shift(m))
    );
    assert_eq!(
        CuiMino::right_shift(CuiMino(m)),
        CuiMino(Mino::right_shift(m))
    );
    assert_eq!(CuiMino::rotate_cw(CuiMino(m)), CuiMino(Mino::rotate_cw(m)));
    assert_eq!(
        CuiMino::rotate_ccw(CuiMino(m)),
        CuiMino(Mino::rotate_ccw(m))
    );
    assert_eq!(CuiMino::soft_drop(CuiMino(m)), CuiMino(Mino::soft_drop(m)));
    assert_eq!(CuiMino::fall(CuiMino(m)), CuiMino(Mino::fall(m)));
    assert_eq!(CuiMino::lock_down(CuiMino(m)), CuiMino(Mino::lock_down(m)));
    assert_eq!(
        CuiMino::reset_lock_down(CuiMino(m)),
        CuiMino(Mino::reset_lock_down(m))
    );
    let delta = Duration::from_millis(100);
    assert_eq!(
        CuiMino::tick_lock_down(CuiMino(m), delta),
        CuiMino(Mino::tick_lock_down(m, delta))
    );
}

fn rows(rows: &[&[Complex<i32>]]) -> Vec<Vec<Complex<i32>>> {
    rows.iter().map(|line| line.to_vec()).collect()
}

fn real(id: i32) -> Complex<i32> {
    Complex::new(id, 0)
}

#[test]
fn board_display_skips_hidden_rows() {
    let (e, i, t, l) = (real(0), real(1), real(3), real(7));
    let board = Board::from_rows(rows(&[&[i, i, i], &[e, e, t], &[l, real(GARBAGE), e]]), 1);
    assert_eq!(CuiBoard(board).to_string(), ". . T\nL # .");
}

#[test]
fn board_display_without_hidden_rows() {
    let text = CuiBoard(Board::new(2, 2, 0)).to_string();
    assert_eq!(text, ". .\n. .");
}

#[test]
fn board_operations_match_core() {
    let board = Board::from_rows(rows(&[&[real(0), real(2)], &[real(1), real(1)]]), 0);
    assert_eq!(
        CuiBoard::clear_line(CuiBoard(board.clone())),
        CuiBoard(Board::clear_line(board.clone()))
    );
    assert_eq!(
        CuiBoard::check_top_out(&CuiBoard(board.clone())),
        Board::check_top_out(&board)
    );
    assert_eq!(
        CuiBoard::check_perfect_clear(&CuiBoard(board.clone())),
        Board::check_perfect_clear(&board)
    );
    // せり上がりは乱数で穴の位置が決まるので、行数と、最下段のブロックの数だけを比べる。
    let raised = CuiBoard::add_line(CuiBoard(board.clone()));
    assert_eq!(raised.rows().len(), board.rows().len());
    assert_eq!(
        raised.rows()[1]
            .iter()
            .filter(|cell| cell.re == GARBAGE)
            .count(),
        1
    );
}

#[test]
fn score_board_operations_match_core() {
    let score_board = ScoreBoard::new(0, 0, 0, false, 2, false, false);
    let cui = CuiScoreBoard(score_board);
    assert_eq!(
        CuiScoreBoard::add_clear(cui),
        CuiScoreBoard(ScoreBoard::add_clear(score_board))
    );
    assert_eq!(
        CuiScoreBoard::add_soft_drop(cui),
        CuiScoreBoard(ScoreBoard::add_soft_drop(score_board))
    );
    assert_eq!(
        CuiScoreBoard::add_hard_drop(cui, 3),
        CuiScoreBoard(ScoreBoard::add_hard_drop(score_board, 3))
    );
    assert_eq!(
        CuiScoreBoard::fall_interval(&cui),
        ScoreBoard::fall_interval(&score_board)
    );
}

#[test]
fn hold_display() {
    let empty = CuiHold::default();
    let filled = CuiHold(vec![held(MinoKind::J, true)]);
    assert_eq!(empty.to_string(), "-");
    assert_eq!(filled.to_string(), "J");
}

#[test]
fn next_preview_limits_count() {
    let next = CuiNext(next(&[MinoKind::I, MinoKind::O, MinoKind::T]));
    assert_eq!(next.preview(2), "I O");
    assert_eq!(next.preview(3), "I O T");
    assert_eq!(next.preview(10), "I O T");
    assert_eq!(next.preview(0), "");
}

#[test]
fn next_preview_empty() {
    assert_eq!(CuiNext(vec![]).preview(5), "");
}

#[test]
fn wrappers_convert_from_and_deref_to_core_types() {
    let board = Board::new(4, 2, 1);
    let wrapped = CuiBoard::from(board.clone());
    assert_eq!(wrapped.0, board);
    // 参照は、core の型の参照としてそのまま渡せる。
    let width = |board: &Board| board.width();
    assert_eq!(width(&wrapped), 4);

    let wrapped = CuiMino::from(mino());
    assert_eq!(wrapped.0, mino());
    assert_eq!(wrapped.index(), mino_at(MinoKind::T, 3, 4).index());
    let kind = |mino: &Mino| mino.kind();
    assert_eq!(kind(&wrapped), MinoKind::T);

    let queue = next(&[MinoKind::I]);
    assert_eq!(CuiNext::from(queue.clone()).0, queue);
    let hold = vec![held(MinoKind::L, false)];
    assert_eq!(CuiHold::from(hold.clone()).0, hold);
}
