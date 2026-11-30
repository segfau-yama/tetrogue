use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::services::BevyPlacementService;
use crate::tetris_core::services::placement::PlacementService;

const E: Cell = Cell::Empty;
const I: Cell = Cell::Mino(MinoKind::I);
const T: Cell = Cell::Mino(MinoKind::T);

fn board(cells: [[Cell; 4]; 4]) -> Board {
    Board {
        cells: cells.map(Vec::from).to_vec(),
        ..Board::new(4, 4, 0)
    }
}

fn mino(kind: MinoKind, i: i32, j: i32) -> Mino {
    Mino::new(kind, Index { i, j })
}

#[test]
fn is_valid_rejects_walls_floor_and_ceiling() {
    let board = Board::new(4, 4, 0);
    // O の左端は行列の列 1 なので、j = -1 までは盤面に収まる。
    for (i, j, expected) in [
        (0, -1, true),
        (0, -2, false),
        (0, 1, true),
        (0, 2, false),
        (2, 0, true),
        (3, 0, false),
        (-1, 0, false),
    ] {
        let mino = mino(MinoKind::O, i, j);
        assert_eq!(
            BevyPlacementService::is_valid(&board, &mino),
            expected,
            "({i}, {j})"
        );
    }
}

#[test]
#[rustfmt::skip]
fn is_valid_rejects_overlap_with_locked_blocks() {
    let board = board([
        [E, E, E, E],
        [E, T, E, E],
        [E, E, E, E],
        [E, E, E, E],
    ]);
    assert!(!BevyPlacementService::is_valid(&board, &mino(MinoKind::I, 0, 0)));
    assert!(BevyPlacementService::is_valid(&board, &mino(MinoKind::I, 1, 0)));
}

#[test]
#[rustfmt::skip]
fn lock_adds_mino_and_keeps_other_blocks() {
    let before = board([
        [E, E, E, E],
        [E, E, E, E],
        [E, E, E, E],
        [T, E, E, T],
    ]);
    let after = board([
        [E, E, E, E],
        [E, E, E, E],
        [I, I, I, I],
        [T, E, E, T],
    ]);
    assert_eq!(BevyPlacementService::lock(before, &mino(MinoKind::I, 1, 0)), after);
}

#[test]
fn hard_drop_lands_on_floor() {
    let dropped = BevyPlacementService::hard_drop(&Board::new(4, 4, 0), mino(MinoKind::I, 0, 0));
    assert_eq!(dropped, mino(MinoKind::I, 2, 0));
}

#[test]
#[rustfmt::skip]
fn hard_drop_lands_on_locked_blocks() {
    let board = board([
        [E, E, E, E],
        [E, E, E, E],
        [E, E, E, E],
        [T, E, E, E],
    ]);
    let dropped = BevyPlacementService::hard_drop(&board, mino(MinoKind::I, 0, 0));
    assert_eq!(dropped, mino(MinoKind::I, 1, 0));
}

#[test]
fn hard_drop_keeps_mino_that_cannot_move() {
    let grounded = mino(MinoKind::I, 2, 0);
    let dropped = BevyPlacementService::hard_drop(&Board::new(4, 4, 0), grounded);
    assert_eq!(dropped, grounded);
}
