use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiHold, GuiMino, GuiNext};
use crate::tetris_core::models::board::BoardService;
use crate::tetris_core::models::mino::MinoService;

fn mino() -> Mino {
    Mino {
        kind: MinoKind::T,
        index: Index { i: 3, j: 4 },
        direction: Direction::East,
    }
}

#[test]
fn mino_operations_match_core() {
    let m = mino();
    assert_eq!(GuiMino(m).shift_left(), GuiMino(m.shift_left()));
    assert_eq!(GuiMino(m).shift_right(), GuiMino(m.shift_right()));
    assert_eq!(GuiMino(m).rotate_cw(), GuiMino(m.rotate_cw()));
    assert_eq!(GuiMino(m).rotate_ccw(), GuiMino(m.rotate_ccw()));
    assert_eq!(GuiMino(m).rotate_half(), GuiMino(m.rotate_half()));
    assert_eq!(GuiMino(m).soft_drop(), GuiMino(m.soft_drop()));
}

#[test]
fn board_clear_lines_matches_core() {
    let board = Board {
        cells: vec![
            vec![Cell::Empty, Cell::Mino(MinoKind::O)],
            vec![Cell::Mino(MinoKind::I); 2],
        ],
        width: 2,
        hidden_rows: 0,
    };
    assert_eq!(
        GuiBoard(board.clone()).clear_lines(),
        GuiBoard(board.clear_lines())
    );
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

    let next = Next(vec![MinoKind::I]);
    assert_eq!(GuiNext::from(next.clone()).0, next);
    let hold = Hold::default();
    assert_eq!(GuiHold::from(hold).0, hold);
}
