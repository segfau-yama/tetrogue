use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Index, LOCK_DOWN_RESETS, Mino, MinoKind};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::adapter_bevy::core::services::{BevyCollisionService, BevyPlacementService};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::placement::PlacementService;

const E: Complex = Complex::ZERO;
const I: Complex = Complex::real(1);
const T: Complex = Complex::real(3);

fn board(cells: [[Complex; 4]; 4]) -> Board {
    Board {
        cells: cells.map(Vec::from).to_vec(),
        ..Board::new(4, 4, 0)
    }
}

fn mino(kind: MinoKind, i: i32, j: i32) -> Mino {
    Mino::new(kind, Index { i, j })
}

fn collide(board: &Board, mino: &Mino) -> bool {
    BevyCollisionService::check_collide(mino, board)
}

#[test]
fn collide_detects_walls_floor_and_ceiling() {
    let board = Board::new(4, 4, 0);
    // O の左端は行列の列 1 なので、j = -1 までは盤面に収まる。
    for (i, j, expected) in [
        (0, -1, false),
        (0, -2, true),
        (0, 1, false),
        (0, 2, true),
        (2, 0, false),
        (3, 0, true),
        (-1, 0, true),
    ] {
        assert_eq!(
            collide(&board, &mino(MinoKind::O, i, j)),
            expected,
            "({i}, {j})"
        );
    }
}

#[test]
#[rustfmt::skip]
fn collide_detects_overlap_with_locked_blocks() {
    let board = board([
        [E, E, E, E],
        [E, T, E, E],
        [E, E, E, E],
        [E, E, E, E],
    ]);
    assert!(collide(&board, &mino(MinoKind::I, 0, 0)));
    assert!(!collide(&board, &mino(MinoKind::I, 1, 0)));
    assert!(!collide(&board, &mino(MinoKind::I, 2, 0)));
}

#[test]
fn collision_is_the_overlap_of_a_real_cell_and_an_imaginary_cell() {
    let sum = Complex::real(3) + Complex::imaginary(1);
    assert!(sum.is_overlapped());
    assert!(!(Complex::ZERO + Complex::imaginary(1)).is_overlapped());
    assert!(!(Complex::real(3) + Complex::ZERO).is_overlapped());
}

#[test]
fn ghost_lands_on_floor_and_keeps_the_mino_otherwise() {
    let landed = BevyPlacementService::ghost(mino(MinoKind::I, 0, 0), &Board::new(4, 4, 0));
    assert_eq!(landed, mino(MinoKind::I, 2, 0));
}

#[test]
#[rustfmt::skip]
fn ghost_lands_on_locked_blocks() {
    let board = board([
        [E, E, E, E],
        [E, E, E, E],
        [E, E, E, E],
        [T, E, E, E],
    ]);
    assert_eq!(BevyPlacementService::ghost(mino(MinoKind::I, 0, 0), &board), mino(MinoKind::I, 1, 0));
}

#[test]
fn ghost_keeps_a_grounded_mino() {
    let grounded = mino(MinoKind::I, 2, 0);
    assert_eq!(
        BevyPlacementService::ghost(grounded, &Board::new(4, 4, 0)),
        grounded
    );
}

#[test]
fn hard_drop_lands_zeroes_the_count_and_scores_two_per_cell() {
    let rotated = Mino {
        last_rotation: Some(crate::adapter_bevy::core::models::mino::Direction::West),
        ..mino(MinoKind::I, 0, 0)
    };
    let (dropped, score_board) =
        BevyPlacementService::hard_drop(rotated, &Board::new(4, 4, 0), ScoreBoard::default());
    assert_eq!(
        dropped,
        Mino {
            count: 0,
            last_rotation: None,
            ..mino(MinoKind::I, 2, 0)
        }
    );
    assert_eq!(score_board.score, 4);
}

#[test]
fn hard_drop_of_a_grounded_mino_adds_nothing_and_keeps_the_rotation() {
    let grounded = Mino {
        last_rotation: Some(crate::adapter_bevy::core::models::mino::Direction::West),
        ..mino(MinoKind::I, 2, 0)
    };
    let (dropped, score_board) =
        BevyPlacementService::hard_drop(grounded, &Board::new(4, 4, 0), ScoreBoard::default());
    assert_eq!(
        dropped,
        Mino {
            count: 0,
            ..grounded
        }
    );
    assert_eq!(score_board, ScoreBoard::default());
}

#[test]
#[rustfmt::skip]
fn lock_adds_mino_only_when_the_lock_down_is_confirmed() {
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
    let waiting = mino(MinoKind::I, 1, 0);
    assert_eq!(BevyPlacementService::lock(&waiting, before.clone()), None);
    let confirmed = Mino { count: 0, ..waiting };
    assert_eq!(BevyPlacementService::lock(&confirmed, before), Some(after));
}

#[test]
fn clear_removes_lines_and_records_the_clear_in_the_score_board() {
    let full = |kind: Complex| vec![kind; 4];
    let board = Board {
        cells: vec![vec![E; 4], vec![E, T, E, E], full(I), full(I)],
        ..Board::new(4, 4, 0)
    };
    let (cleared, score_board) = BevyPlacementService::clear(board, ScoreBoard::default(), false);
    assert_eq!(cleared.cells[3], vec![E, T, E, E]);
    assert_eq!(cleared.cells[1], vec![E; 4]);
    assert_eq!(
        score_board,
        ScoreBoard {
            score: 300,
            lines: 2,
            combo: 1,
            last_lines: 2,
            ..ScoreBoard::default()
        }
    );
}

#[test]
fn clear_records_spin_and_perfect_clear() {
    let board = Board {
        cells: vec![vec![I; 4]],
        ..Board::new(4, 1, 0)
    };
    let (cleared, score_board) = BevyPlacementService::clear(board, ScoreBoard::default(), true);
    assert_eq!(cleared, Board::new(4, 1, 0));
    assert!(score_board.spin && score_board.perfect_clear);
    assert_eq!(score_board.last_lines, 1);
    assert_eq!(score_board.score, 800 + 800);
}

#[test]
fn clear_without_lines_resets_the_combo() {
    let before = ScoreBoard {
        combo: 3,
        ..ScoreBoard::default()
    };
    let (_, after) = BevyPlacementService::clear(Board::new(4, 4, 0), before, false);
    assert_eq!((after.combo, after.last_lines, after.score), (0, 0, 0));
}

#[test]
fn lock_is_refused_after_fifteen_resets_and_allowed_on_the_next() {
    let mut mino = Mino::new(MinoKind::I, Index { i: 2, j: 0 });
    for _ in 0..LOCK_DOWN_RESETS {
        mino = Mino::reset_lock_down(mino);
    }
    let board = || Board::new(4, 4, 0);
    assert_eq!(BevyPlacementService::lock(&mino, board()), None);
    let sixteenth = Mino::reset_lock_down(mino);
    assert!(BevyPlacementService::lock(&sixteenth, board()).is_some());
    assert!(BevyPlacementService::lock(&Mino::lock_down(mino), board()).is_some());
}
