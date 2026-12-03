use crate::fixtures::{E, block, board};
use tetrogue::adapter_bevy::core::models::board::{Board, GARBAGE};
use tetrogue::tetris_core::models::board::BoardModel;

const T: num_complex::Complex<i32> = block(3);

#[test]
fn new_makes_empty_board_with_hidden_rows() {
    let made = Board::new(2, 2, 1);
    assert_eq!(made.rows(), [vec![E, E], vec![E, E], vec![E, E]]);
    assert_eq!((made.width(), made.hidden_rows()), (2, 1));
}

#[test]
fn the_standard_board_is_ten_by_forty_with_twenty_hidden_rows() {
    let standard = Board::new(10, 20, 20);
    assert_eq!(standard.rows().len(), 40);
    assert!(standard.rows().iter().all(|line| line.len() == 10));
    assert_eq!((standard.width(), standard.hidden_rows()), (10, 20));
}

#[test]
fn from_rows_keeps_the_cells() {
    let rows = vec![vec![E, T], vec![T, E]];
    let made = Board::from_rows(rows.clone(), 1);
    assert_eq!(made.rows(), rows);
    assert_eq!((made.width(), made.hidden_rows()), (2, 1));
}

#[test]
fn cells_are_real_numbers() {
    let board = board([[E, E], [E, E], [E, E], [T, E]]);
    assert_eq!(board.rows()[3][0], T);
    assert_eq!(board.rows()[3][0].im, 0);
}

#[test]
#[rustfmt::skip]
fn clear_line_removes_separate_rows_and_drops_the_rest() {
    let before = board([
        [T, E],
        [T, T],
        [E, T],
        [T, T],
    ]);
    let after = board([
        [E, E],
        [E, E],
        [T, E],
        [E, T],
    ]);
    assert_eq!(Board::clear_line(before), after);
}

#[test]
#[rustfmt::skip]
fn clear_line_keeps_board_without_full_rows() {
    let board = board([
        [E, E],
        [E, E],
        [E, T],
        [T, E],
    ]);
    assert_eq!(Board::clear_line(board.clone()), board);
}

#[test]
fn add_line_raises_everything_and_leaves_one_hole_at_the_bottom() {
    let before = board([[E, E], [E, E], [E, T], [T, E]]);
    let all_ok = (0..20)
        .map(|_| Board::add_line(before.clone()))
        .all(|after| {
            let bottom = &after.rows()[3];
            after.rows()[..3] == before.rows()[1..]
                && bottom.iter().filter(|&&cell| cell == E).count() == 1
                && bottom
                    .iter()
                    .filter(|&&cell| cell != E)
                    .all(|&cell| cell == block(GARBAGE))
        });
    assert!(all_ok);
}

#[test]
fn top_out_is_a_block_in_the_top_row() {
    assert!(!Board::check_top_out(&Board::new(10, 20, 20)));
    // 最上段より下のブロックは、トップアウトではない。
    let second_row = board([[E, E], [E, T], [E, E], [E, E]]);
    assert!(!Board::check_top_out(&second_row));
    let top_row = board([[E, T], [E, E], [E, E], [E, E]]);
    assert!(Board::check_top_out(&top_row));
}

#[test]
fn raising_a_garbage_line_moves_a_block_into_the_top_row() {
    let before = board([[E, E], [E, T], [E, T], [T, E]]);
    assert!(!Board::check_top_out(&before));
    assert!(Board::check_top_out(&Board::add_line(before)));
}

#[test]
fn perfect_clear_needs_every_cell_empty() {
    assert!(Board::check_perfect_clear(&Board::new(4, 4, 2)));
    let one_block = board([[E, E], [E, E], [E, E], [E, T]]);
    assert!(!Board::check_perfect_clear(&one_block));
    // 隠し行のブロックも残っているとみなす。
    let hidden = board([[T, E], [E, E], [E, E], [E, E]]);
    assert!(!Board::check_perfect_clear(&hidden));
}

#[test]
#[should_panic(expected = "行の長さを揃える")]
fn from_rows_rejects_rows_of_different_lengths() {
    Board::from_rows(vec![vec![E, E], vec![E]], 0);
}

#[test]
#[should_panic(expected = "盤面の幅は1以上にする")]
fn from_rows_rejects_no_rows() {
    Board::from_rows(vec![], 0);
}

#[test]
#[should_panic(expected = "盤面の幅は1以上にする")]
fn from_rows_rejects_zero_width() {
    Board::from_rows(vec![vec![], vec![]], 0);
}

#[test]
#[should_panic(expected = "隠し行の数は、行数以下にする")]
fn from_rows_rejects_more_hidden_rows_than_rows() {
    Board::from_rows(vec![vec![E], vec![E]], 3);
}

#[test]
fn from_rows_accepts_all_rows_hidden() {
    let made = Board::from_rows(vec![vec![E], vec![E]], 2);
    assert_eq!(made.hidden_rows(), 2);
}
