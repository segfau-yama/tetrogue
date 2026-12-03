use crate::fixtures::{CONFIRMED, E, block, board, facing, lock_down_of, mino, rotated_from};
use std::time::Duration;
use tetrogue::adapter_bevy::core::models::board::Board;
use tetrogue::adapter_bevy::core::models::mino::{
    Direction, LOCK_DOWN_COUNT, LOCK_DOWN_RESETS, LOCK_DOWN_TIME, Mino, MinoKind, MinoState,
};
use tetrogue::adapter_bevy::core::models::score_board::ScoreBoard;
use tetrogue::adapter_bevy::core::services::BevyPlacementService;
use tetrogue::tetris_core::models::mino::MinoModel;
use tetrogue::tetris_core::services::placement::PlacementService;

const I: num_complex::Complex<i32> = block(1);
const T: num_complex::Complex<i32> = block(3);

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
fn ghost_lands_at_the_bottom_of_a_forty_row_board() {
    let landed = BevyPlacementService::ghost(mino(MinoKind::I, 19, 3), &Board::new(10, 20, 20));
    assert_eq!(landed, mino(MinoKind::I, 38, 3));
}

#[test]
fn hard_drop_lands_confirms_the_lock_down_and_scores_two_per_cell() {
    let rotated = Mino::new(
        MinoKind::I,
        mino(MinoKind::I, 0, 0).index(),
        Direction::North,
        rotated_from(Direction::West),
    );
    let (dropped, score_board) =
        BevyPlacementService::hard_drop(rotated, &Board::new(4, 4, 0), ScoreBoard::default());
    assert_eq!(
        dropped,
        Mino::new(
            MinoKind::I,
            mino(MinoKind::I, 2, 0).index(),
            Direction::North,
            CONFIRMED
        )
    );
    assert_eq!(score_board.score(), 4);
}

#[test]
fn hard_drop_of_a_grounded_mino_adds_nothing_and_keeps_the_rotation() {
    let grounded = Mino::new(
        MinoKind::I,
        mino(MinoKind::I, 2, 0).index(),
        Direction::North,
        rotated_from(Direction::West),
    );
    let (dropped, score_board) =
        BevyPlacementService::hard_drop(grounded, &Board::new(4, 4, 0), ScoreBoard::default());
    assert_eq!(dropped, <Mino as MinoModel>::lock_down(grounded));
    assert_eq!(
        lock_down_of(&dropped),
        (0, LOCK_DOWN_TIME, Some(Direction::West))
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
    let confirmed = <Mino as MinoModel>::lock_down(waiting);
    assert_eq!(BevyPlacementService::lock(&confirmed, before), Some(after));
}

#[test]
fn lock_ignores_minos_that_are_not_moving() {
    let ready = |state| {
        Mino::new(
            MinoKind::I,
            mino(MinoKind::I, 2, 0).index(),
            Direction::North,
            state,
        )
    };
    for state in [
        MinoState::Next { count: 0 },
        MinoState::Hold { locked: false },
    ] {
        assert_eq!(
            BevyPlacementService::lock(&ready(state), Board::new(4, 4, 0)),
            None
        );
    }
}

#[test]
fn lock_does_not_write_cells_outside_the_board() {
    // I の4マスが床(行 4)の外にあるときは、何も書かない。
    let confirmed = <Mino as MinoModel>::lock_down(mino(MinoKind::I, 3, 0));
    let locked = BevyPlacementService::lock(&confirmed, Board::new(4, 4, 0));
    assert_eq!(locked, Some(Board::new(4, 4, 0)));
}

#[test]
fn clear_removes_lines_and_records_the_clear_in_the_score_board() {
    let board = board([[E; 4], [E, T, E, E], [I; 4], [I; 4]]);
    let (cleared, score_board) = BevyPlacementService::clear(board, ScoreBoard::default(), false);
    assert_eq!(cleared.rows()[3], vec![E, T, E, E]);
    assert_eq!(cleared.rows()[1], vec![E; 4]);
    assert_eq!(
        score_board,
        ScoreBoard::new(300, 2, 1, false, 2, false, false)
    );
}

#[test]
fn clear_records_spin_and_perfect_clear() {
    let board = board([[I; 4]]);
    let (cleared, score_board) = BevyPlacementService::clear(board, ScoreBoard::default(), true);
    assert_eq!(cleared, Board::new(4, 1, 0));
    assert!(score_board.spin() && score_board.perfect_clear());
    assert_eq!(score_board.last_lines(), 1);
    assert_eq!(score_board.score(), 800 + 800);
}

#[test]
fn clear_without_lines_resets_the_combo() {
    let before = ScoreBoard::new(0, 0, 3, false, 0, false, false);
    let (_, after) = BevyPlacementService::clear(Board::new(4, 4, 0), before, false);
    assert_eq!(
        (after.combo(), after.last_lines(), after.score()),
        (0, 0, 0)
    );
}

#[test]
fn lock_is_refused_after_fifteen_resets_and_allowed_on_the_next() {
    let start = facing(MinoKind::I, 2, 0, Direction::North);
    let fifteenth =
        (0..LOCK_DOWN_RESETS).fold(start, |mino, _| <Mino as MinoModel>::reset_lock_down(mino));
    let board = || Board::new(4, 4, 0);
    assert_eq!(lock_down_of(&fifteenth).0, 1);
    assert_eq!(BevyPlacementService::lock(&fifteenth, board()), None);
    let sixteenth = <Mino as MinoModel>::reset_lock_down(fifteenth);
    assert!(BevyPlacementService::lock(&sixteenth, board()).is_some());
    assert!(
        BevyPlacementService::lock(&<Mino as MinoModel>::lock_down(fifteenth), board()).is_some()
    );
}

#[test]
fn lock_waits_for_the_half_second_countdown() {
    let start = mino(MinoKind::I, 2, 0);
    let board = || Board::new(4, 4, 0);
    assert_eq!(
        lock_down_of(&start),
        (LOCK_DOWN_COUNT, LOCK_DOWN_TIME, None)
    );
    let almost =
        <Mino as MinoModel>::tick_lock_down(start, LOCK_DOWN_TIME - Duration::from_millis(1));
    assert_eq!(BevyPlacementService::lock(&almost, board()), None);
    let expired = <Mino as MinoModel>::tick_lock_down(almost, Duration::from_millis(1));
    assert!(BevyPlacementService::lock(&expired, board()).is_some());
}
