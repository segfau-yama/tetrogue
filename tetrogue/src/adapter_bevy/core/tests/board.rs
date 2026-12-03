use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Index, MinoKind};
use crate::tetris_core::models::board::BoardModel;

const E: Complex = Complex::ZERO;
const T: Complex = Complex::real(3);

fn board(cells: [[Complex; 2]; 4]) -> Board {
    Board {
        cells: cells.map(Vec::from).to_vec(),
        ..Board::new(2, 4, 0)
    }
}

#[test]
fn new_makes_empty_board_with_hidden_rows() {
    let expected = Board {
        cells: vec![vec![E, E], vec![E, E], vec![E, E]],
        width: 2,
        hidden_rows: 1,
        overflowed: false,
    };
    assert_eq!(Board::new(2, 2, 1), expected);
}

#[test]
fn cells_are_real_numbers_and_the_outside_is_filled() {
    let board = board([[E, E], [E, E], [E, E], [T, E]]);
    assert_eq!(board.at(Index { i: 3, j: 0 }), T);
    assert_eq!(board.at(Index { i: 3, j: 0 }).im, 0);
    assert_eq!(board.cell(Index { i: 3, j: 0 }), Cell::Mino(MinoKind::T));
    assert_eq!(board.cell(Index { i: 0, j: 0 }), Cell::Empty);
    for (i, j) in [(-1, 0), (0, -1), (0, 2), (4, 0)] {
        assert_ne!(board.at(Index { i, j }), E, "({i}, {j})");
    }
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
    let after = (0..20)
        .map(|_| Board::add_line(before.clone()))
        .all(|after| {
            let bottom = &after.cells[3];
            after.cells[..3] == before.cells[1..]
                && bottom.iter().filter(|&&cell| cell == E).count() == 1
                && bottom.iter().all(|cell| cell.im == 0)
                && !after.overflowed
        });
    assert!(after);
}

#[test]
fn add_line_past_the_top_is_a_top_out_only_when_blocks_are_pushed_out() {
    let empty_top = board([[E, E], [E, E], [E, T], [T, E]]);
    assert!(!Board::check_top_out(&Board::add_line(empty_top)));
    let blocked_top = board([[E, T], [E, E], [E, T], [T, E]]);
    let pushed = Board::add_line(blocked_top);
    assert!(Board::check_top_out(&pushed));
    // 一度超えたことは、そのあとのせり上がりや消去で消えない。
    assert!(Board::check_top_out(&Board::clear_line(Board::add_line(
        pushed
    ))));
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
