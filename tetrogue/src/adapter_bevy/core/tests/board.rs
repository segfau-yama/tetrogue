use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::tetris_core::models::board::BoardService;

const E: Cell = Cell::Empty;
const T: Cell = Cell::Mino(MinoKind::T);

fn board(cells: [[Cell; 2]; 4]) -> Board {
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
    };
    assert_eq!(Board::new(2, 2, 1), expected);
}

#[test]
#[rustfmt::skip]
fn clear_lines_removes_separate_rows_and_drops_the_rest() {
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
    assert_eq!(before.clear_lines(), after);
}

#[test]
#[rustfmt::skip]
fn clear_lines_keeps_board_without_full_rows() {
    let board = board([
        [E, E],
        [E, E],
        [E, T],
        [T, E],
    ]);
    assert_eq!(board.clone().clear_lines(), board);
}
