use super::fixtures::{held, next};
use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiHold, GuiMino, GuiNext, GuiScore, LockResult};
use crate::tetris_core::models::board::BoardModel;
use crate::tetris_core::models::mino::MinoModel;

fn mino() -> Mino {
    Mino {
        index: Index { i: 3, j: 4 },
        direction: Direction::East,
        ..Mino::new(MinoKind::T, Index { i: 3, j: 4 })
    }
}

#[test]
fn mino_operations_match_core() {
    let m = mino();
    assert_eq!(
        GuiMino::left_shift(GuiMino(m)),
        GuiMino(<Mino as MinoModel>::left_shift(m))
    );
    assert_eq!(
        GuiMino::right_shift(GuiMino(m)),
        GuiMino(<Mino as MinoModel>::right_shift(m))
    );
    assert_eq!(
        GuiMino::rotate_cw(GuiMino(m)),
        GuiMino(<Mino as MinoModel>::rotate_cw(m))
    );
    assert_eq!(
        GuiMino::rotate_ccw(GuiMino(m)),
        GuiMino(<Mino as MinoModel>::rotate_ccw(m))
    );
    assert_eq!(
        GuiMino::soft_drop(GuiMino(m)),
        GuiMino(<Mino as MinoModel>::soft_drop(m))
    );
    assert_eq!(
        GuiMino::fall(GuiMino(m)),
        GuiMino(<Mino as MinoModel>::fall(m))
    );
    assert_eq!(
        GuiMino::lock_down(GuiMino(m)),
        GuiMino(<Mino as MinoModel>::lock_down(m))
    );
    assert_eq!(
        GuiMino::reset_lock_down(GuiMino(m)),
        GuiMino(<Mino as MinoModel>::reset_lock_down(m))
    );
}

#[test]
fn board_operations_match_core() {
    let board = Board {
        cells: vec![
            vec![Complex::ZERO, Complex::from(Cell::Mino(MinoKind::O))],
            vec![Complex::from(Cell::Mino(MinoKind::I)); 2],
        ],
        width: 2,
        hidden_rows: 0,
        overflowed: false,
    };
    assert_eq!(
        GuiBoard::clear_line(GuiBoard(board.clone())),
        GuiBoard(<Board as BoardModel>::clear_line(board.clone()))
    );
    assert_eq!(
        GuiBoard::check_perfect_clear(&GuiBoard(board.clone())),
        <Board as BoardModel>::check_perfect_clear(&board)
    );
    assert_eq!(
        GuiBoard::check_top_out(&GuiBoard(board.clone())),
        <Board as BoardModel>::check_top_out(&board)
    );
    // せり上がりは、乱数で穴の位置が決まるので、形だけ確かめる。
    let raised = GuiBoard::add_line(GuiBoard(board.clone()));
    assert_eq!(raised.cells.len(), board.cells.len());
    assert_eq!(raised.cells[0], board.cells[1]);
    assert!(raised.overflowed);
}

#[test]
fn wrappers_convert_from_and_deref_to_core_types() {
    let board = Board::new(4, 2, 1);
    let wrapped = GuiBoard::from(board.clone());
    assert_eq!(wrapped.0, board);
    // 参照は、core の型の参照としてそのまま渡せる。
    let width = |board: &Board| board.width;
    assert_eq!(width(&wrapped), 4);

    let wrapped = GuiMino::from(mino());
    assert_eq!(wrapped.0, mino());
    let kind = |mino: &Mino| mino.kind;
    assert_eq!(kind(&wrapped), MinoKind::T);

    let queue = next(&[MinoKind::I]);
    assert_eq!(GuiNext::from(queue.clone()).0, queue);
    let hold = held(MinoKind::L, true).unwrap();
    assert_eq!(GuiHold::from(hold).0, Some(hold));
    assert_eq!(GuiHold::default().0, None);
    let score_board = ScoreBoard {
        score: 100,
        ..ScoreBoard::default()
    };
    assert_eq!(GuiScore::from(score_board).0, score_board);
}

#[test]
fn lock_result_reads_clear_record_and_score_difference() {
    let before = ScoreBoard {
        score: 100,
        combo: 1,
        back_to_back: true,
        ..ScoreBoard::default()
    };
    // スピンで2ライン消し、Back-to-Back と REN 1 が付いた。
    let after = ScoreBoard {
        score: 1900,
        lines: 2,
        combo: 2,
        back_to_back: true,
        last_lines: 2,
        spin: true,
        ..before
    };
    assert_eq!(
        LockResult::new(&before, &after),
        LockResult {
            spin: true,
            lines: 2,
            back_to_back: true,
            ren: 1,
            perfect_clear: false,
            points: 1800,
        }
    );
    // 消去のない固定は、REN も Back-to-Back も 0 / 偽で、Perfect Clear にもならない。
    let none = ScoreBoard {
        combo: 0,
        perfect_clear: true,
        ..before
    };
    assert_eq!(LockResult::new(&before, &none), LockResult::default());
}
