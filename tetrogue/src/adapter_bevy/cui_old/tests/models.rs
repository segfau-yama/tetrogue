use crate::adapter_bevy::cui_old::legacy::models::board::{Board, Cell};
use crate::adapter_bevy::cui_old::legacy::models::hold::Hold;
use crate::adapter_bevy::cui_old::legacy::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::cui_old::legacy::models::next::Next;
use crate::adapter_bevy::cui_old::models::{
    CuiBoard, CuiCell, CuiHold, CuiMino, CuiMinoKind, CuiNext,
};
use crate::adapter_bevy::cui_old::legacy::traits::BoardService;
use crate::adapter_bevy::cui_old::legacy::traits::MinoService;

fn mino() -> Mino {
    Mino {
        kind: MinoKind::T,
        index: Index { i: 3, j: 4 },
        direction: Direction::East,
    }
}

#[test]
fn mino_kind_is_one_letter() {
    let letters = MinoKind::ALL.map(|kind| CuiMinoKind(kind).to_string());
    assert_eq!(letters, ["I", "O", "T", "S", "Z", "J", "L"]);
}

#[test]
fn cell_is_dot_or_kind_letter() {
    assert_eq!(CuiCell(Cell::Empty).to_string(), ".");
    assert_eq!(CuiCell(Cell::Mino(MinoKind::S)).to_string(), "S");
}

#[test]
fn mino_operations_match_core() {
    let m = mino();
    assert_eq!(CuiMino(m).shift_left(), CuiMino(m.shift_left()));
    assert_eq!(CuiMino(m).shift_right(), CuiMino(m.shift_right()));
    assert_eq!(CuiMino(m).rotate_cw(), CuiMino(m.rotate_cw()));
    assert_eq!(CuiMino(m).rotate_ccw(), CuiMino(m.rotate_ccw()));
    assert_eq!(CuiMino(m).rotate_half(), CuiMino(m.rotate_half()));
    assert_eq!(CuiMino(m).soft_drop(), CuiMino(m.soft_drop()));
}

#[test]
fn board_display_skips_hidden_rows() {
    let board = Board {
        cells: vec![
            vec![Cell::Mino(MinoKind::I); 3],
            vec![Cell::Empty, Cell::Empty, Cell::Mino(MinoKind::T)],
            vec![Cell::Mino(MinoKind::L), Cell::Empty, Cell::Empty],
        ],
        width: 3,
        hidden_rows: 1,
    };
    assert_eq!(CuiBoard(board).to_string(), ". . T\nL . .");
}

#[test]
fn board_display_without_hidden_rows() {
    let text = CuiBoard(Board::new(2, 2, 0)).to_string();
    assert_eq!(text, ". .\n. .");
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
        CuiBoard(board.clone()).clear_lines(),
        CuiBoard(board.clear_lines())
    );
}

#[test]
fn hold_display() {
    let empty = CuiHold(Hold::default());
    let held = CuiHold(Hold {
        kind: Some(MinoKind::J),
        used: true,
    });
    assert_eq!(empty.to_string(), "-");
    assert_eq!(held.to_string(), "J");
}

#[test]
fn next_preview_limits_count() {
    let next = CuiNext(Next(vec![MinoKind::I, MinoKind::O, MinoKind::T]));
    assert_eq!(next.preview(2), "I O");
    assert_eq!(next.preview(3), "I O T");
    assert_eq!(next.preview(10), "I O T");
    assert_eq!(next.preview(0), "");
}

#[test]
fn next_preview_empty() {
    assert_eq!(CuiNext(Next::default()).preview(5), "");
}

#[test]
fn wrappers_convert_from_and_deref_to_core_types() {
    let board = Board::new(4, 2, 1);
    let wrapped = CuiBoard::from(board.clone());
    assert_eq!(wrapped.0, board);
    // 参照は、core の型の参照としてそのまま渡せる。
    let width = |board: &Board| board.width;
    assert_eq!(width(&wrapped), 4);

    let wrapped = CuiMino::from(mino());
    assert_eq!(wrapped.0, mino());
    let kind = |mino: &Mino| mino.kind;
    assert_eq!(kind(&wrapped), MinoKind::T);

    let next = Next(vec![MinoKind::I]);
    assert_eq!(CuiNext::from(next.clone()).0, next);
    let hold = Hold::default();
    assert_eq!(CuiHold::from(hold).0, hold);
}
