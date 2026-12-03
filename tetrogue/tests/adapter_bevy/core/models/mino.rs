use crate::fixtures::{CONFIRMED, MOVE, facing, lock_down_of, mino, rotated_from};
use std::collections::HashSet;
use std::time::Duration;
use tetrogue::adapter_bevy::core::models::mino::{
    Direction, Index, LOCK_DOWN_COUNT, LOCK_DOWN_RESETS, LOCK_DOWN_TIME, Mino, MinoKind, MinoState,
    SPAWN_ROW,
};
use tetrogue::tetris_core::models::mino::MinoModel;

fn t() -> Mino {
    mino(MinoKind::T, 2, 3)
}

#[test]
fn constructor_and_accessors_round_trip() {
    let index = Index { i: 4, j: 5 };
    let state = MinoState::Hold { locked: true };
    let mino = Mino::new(MinoKind::S, index, Direction::West, state);
    assert_eq!(mino.kind(), MinoKind::S);
    assert_eq!(mino.index(), index);
    assert_eq!(mino.direction(), Direction::West);
    assert_eq!(mino.state(), state);
}

#[test]
fn shift_changes_only_j() {
    let at = |j| mino(MinoKind::T, 2, j);
    assert_eq!(Mino::left_shift(t()), at(2));
    assert_eq!(Mino::right_shift(t()), at(4));
}

#[test]
fn soft_drop_and_fall_change_only_i() {
    let lower = mino(MinoKind::T, 3, 3);
    assert_eq!(Mino::soft_drop(t()), lower);
    assert_eq!(Mino::fall(t()), lower);
}

#[test]
fn rotate_changes_direction_and_records_the_rotation() {
    use Direction::{East, North, South, West};
    for (from, cw, ccw) in [
        (North, East, West),
        (East, South, North),
        (South, West, East),
        (West, North, South),
    ] {
        let start = facing(MinoKind::T, 2, 3, from);
        let rotated = |direction| {
            Mino::new(
                MinoKind::T,
                Index { i: 2, j: 3 },
                direction,
                rotated_from(from),
            )
        };
        assert_eq!(Mino::rotate_cw(start), rotated(cw));
        assert_eq!(Mino::rotate_ccw(start), rotated(ccw));
    }
}

#[test]
fn rotation_is_recorded_until_the_next_move() {
    let rotated = Mino::rotate_cw(t());
    assert_eq!(lock_down_of(&rotated).2, Some(Direction::North));
    assert_eq!(lock_down_of(&t()).2, None);
    // 移動・落下は記録を解除する。
    for moved in [
        Mino::left_shift(rotated),
        Mino::right_shift(rotated),
        Mino::soft_drop(rotated),
        Mino::fall(rotated),
    ] {
        assert_eq!(lock_down_of(&moved).2, None);
    }
    // 回転を続けても、記録は残る。
    assert!(lock_down_of(&Mino::rotate_ccw(rotated)).2.is_some());
}

#[test]
fn moves_and_rotations_keep_the_lock_down_data() {
    let ticking = Mino::tick_lock_down(Mino::reset_lock_down(t()), Duration::from_millis(100));
    let (count, timer, _) = lock_down_of(&ticking);
    for moved in [
        Mino::left_shift(ticking),
        Mino::soft_drop(ticking),
        Mino::rotate_cw(ticking),
        Mino::rotate_ccw(ticking),
    ] {
        let (c, tm, _) = lock_down_of(&moved);
        assert_eq!((c, tm), (count, timer));
    }
}

#[test]
fn minos_that_are_not_moving_ignore_moves_rotations_and_lock_down() {
    for state in [
        MinoState::Next { count: 2 },
        MinoState::Hold { locked: true },
    ] {
        let still = Mino::new(MinoKind::T, Index { i: 2, j: 3 }, Direction::North, state);
        for mino in [
            Mino::soft_drop(still),
            Mino::rotate_cw(still),
            Mino::lock_down(still),
            Mino::reset_lock_down(still),
            Mino::tick_lock_down(still, Duration::from_secs(1)),
        ] {
            assert_eq!(mino.state(), state);
        }
    }
    let rotated = Mino::rotate_cw(Mino::new(
        MinoKind::T,
        Index { i: 2, j: 3 },
        Direction::North,
        MinoState::Hold { locked: false },
    ));
    assert_eq!(rotated.direction(), Direction::East);
}

#[test]
fn lock_down_confirms_and_reset_consumes_one_chance() {
    assert_eq!(lock_down_of(&t()).0, LOCK_DOWN_COUNT);
    assert_eq!(LOCK_DOWN_COUNT, LOCK_DOWN_RESETS + 1);
    assert_eq!(lock_down_of(&Mino::lock_down(t())).0, 0);
    assert_eq!(
        lock_down_of(&Mino::reset_lock_down(t())).0,
        LOCK_DOWN_COUNT - 1
    );
    let spent = Mino::lock_down(t());
    assert_eq!(lock_down_of(&Mino::reset_lock_down(spent)).0, 0);
}

#[test]
fn lock_down_allows_exactly_fifteen_resets() {
    let fifteenth = (0..LOCK_DOWN_RESETS).fold(t(), |mino, _| {
        let reset = Mino::reset_lock_down(mino);
        assert_ne!(lock_down_of(&reset).0, 0, "15回目までは確定しない");
        reset
    });
    // 16回目のやり直しで確定する。
    assert_eq!(lock_down_of(&Mino::reset_lock_down(fifteenth)).0, 0);
    assert_eq!(lock_down_of(&Mino::lock_down(fifteenth)).0, 0);
}

#[test]
fn lock_down_keeps_the_timer_and_the_rotation() {
    let rotated = Mino::rotate_cw(t());
    let confirmed = Mino::lock_down(rotated);
    assert_eq!(
        lock_down_of(&confirmed),
        (0, LOCK_DOWN_TIME, Some(Direction::North))
    );
}

#[test]
fn reset_lock_down_restores_the_timer() {
    let ticked = Mino::tick_lock_down(t(), Duration::from_millis(300));
    assert_eq!(lock_down_of(&ticked).1, Duration::from_millis(200));
    let reset = Mino::reset_lock_down(ticked);
    assert_eq!(lock_down_of(&reset).1, LOCK_DOWN_TIME);
}

#[test]
fn tick_lock_down_counts_down_and_confirms_at_zero() {
    let ticked = Mino::tick_lock_down(t(), Duration::from_millis(200));
    assert_eq!(
        lock_down_of(&ticked),
        (LOCK_DOWN_COUNT, Duration::from_millis(300), None)
    );
    // 0.5 秒に届くまでは、回数は減らない。
    let almost = Mino::tick_lock_down(t(), LOCK_DOWN_TIME - Duration::from_millis(1));
    assert_eq!(lock_down_of(&almost).0, LOCK_DOWN_COUNT);
    // ちょうど 0 になったら確定する。
    let zero = Mino::tick_lock_down(almost, Duration::from_millis(1));
    assert_eq!(lock_down_of(&zero), (0, Duration::ZERO, None));
    // 残りより長く進めても、0 で止まる。
    let over = Mino::tick_lock_down(t(), Duration::from_secs(5));
    assert_eq!(lock_down_of(&over), (0, Duration::ZERO, None));
}

#[test]
fn tick_lock_down_accumulates_over_frames() {
    let frame = Duration::from_millis(100);
    let after_four = (0..4).fold(t(), |mino, _| Mino::tick_lock_down(mino, frame));
    assert_eq!(lock_down_of(&after_four).0, LOCK_DOWN_COUNT);
    assert_eq!(lock_down_of(&Mino::tick_lock_down(after_four, frame)).0, 0);
}

#[test]
fn an_operation_restarts_the_countdown_so_the_mino_is_not_confirmed() {
    // 0.4 秒たって操作すると、また 0.5 秒数える。
    let late = Mino::tick_lock_down(t(), Duration::from_millis(400));
    let reset = Mino::reset_lock_down(late);
    let later = Mino::tick_lock_down(reset, Duration::from_millis(400));
    assert_eq!(lock_down_of(&later).0, LOCK_DOWN_COUNT - 1);
    assert_eq!(lock_down_of(&later).1, Duration::from_millis(100));
}

#[test]
fn fresh_move_state_starts_with_the_full_count_and_timer() {
    assert_eq!(t().state(), MOVE);
    assert_eq!(lock_down_of(&t()), (LOCK_DOWN_COUNT, LOCK_DOWN_TIME, None));
    assert_eq!(LOCK_DOWN_TIME, Duration::from_millis(500));
    assert_eq!(CONFIRMED, Mino::lock_down(t()).state());
}

#[test]
fn spawn_row_is_the_bottom_hidden_row_of_a_forty_row_board() {
    assert_eq!(SPAWN_ROW, 19);
}

#[test]
fn kind_ids_are_distinct_and_round_trip() {
    let ids: HashSet<_> = MinoKind::ALL.iter().map(|kind| kind.id()).collect();
    assert_eq!(ids.len(), 7);
    assert!(
        MinoKind::ALL
            .iter()
            .all(|&kind| MinoKind::from_id(kind.id()) == Some(kind))
    );
    assert_eq!(MinoKind::from_id(0), None);
}

#[test]
fn every_mino_has_four_distinct_cells_inside_its_shape() {
    for kind in MinoKind::ALL {
        let size = kind.shape().len();
        assert!(kind.shape().iter().all(|line| line.len() == size));
        for direction in [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ] {
            let cells: HashSet<_> = facing(kind, 0, 0, direction)
                .cells()
                .iter()
                .map(|c| (c.i, c.j))
                .collect();
            let inside = 0..size as i32;
            assert_eq!(cells.len(), 4, "{kind:?} {direction:?}");
            assert!(
                cells
                    .iter()
                    .all(|(i, j)| inside.contains(i) && inside.contains(j)),
                "{kind:?} {direction:?}"
            );
        }
    }
}

#[test]
fn t_facing_east_points_right() {
    let cells: HashSet<_> = facing(MinoKind::T, 2, 3, Direction::East)
        .cells()
        .iter()
        .map(|c| (c.i - 2, c.j - 3))
        .collect();
    assert_eq!(cells, HashSet::from([(0, 1), (1, 1), (1, 2), (2, 1)]));
}

#[test]
fn spawn_index_centers_the_shape_on_the_spawn_row() {
    use tetrogue::adapter_bevy::core::models::mino::SPAWN_ROW;
    assert_eq!(MinoKind::I.spawn_index().i, SPAWN_ROW);
    assert_eq!(MinoKind::I.spawn_index().j, 3);
    assert_eq!(MinoKind::T.spawn_index().j, 3);
    assert_eq!(MinoKind::O.spawn_index().j, 3);
}
