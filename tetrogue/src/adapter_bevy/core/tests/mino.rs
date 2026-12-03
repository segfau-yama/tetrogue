use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{
    Direction, Index, LOCK_DOWN_COUNT, LOCK_DOWN_RESETS, Mino, MinoKind, MinoState,
};
use crate::tetris_core::models::mino::MinoModel;
use std::collections::HashSet;

const START: Index = Index { i: 2, j: 3 };

fn t() -> Mino {
    Mino::new(MinoKind::T, START)
}

#[test]
fn shift_changes_only_j() {
    let at = |j| Mino {
        index: Index { j, ..START },
        ..t()
    };
    assert_eq!(Mino::left_shift(t()), at(2));
    assert_eq!(Mino::right_shift(t()), at(4));
}

#[test]
fn soft_drop_and_fall_change_only_i() {
    let lower = Mino {
        index: Index { i: 3, ..START },
        ..t()
    };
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
        let facing = Mino {
            direction: from,
            ..t()
        };
        let rotated = |direction| Mino {
            direction,
            last_rotation: Some(from),
            ..t()
        };
        assert_eq!(Mino::rotate_cw(facing), rotated(cw));
        assert_eq!(Mino::rotate_ccw(facing), rotated(ccw));
    }
}

#[test]
fn rotate_half_turns_around_and_records_the_rotation() {
    let half = t().rotate_half();
    assert_eq!(half.direction, Direction::South);
    assert_eq!(half.last_rotation, Some(Direction::North));
}

#[test]
fn rotation_is_recorded_until_the_next_move() {
    let rotated = Mino::rotate_cw(t());
    assert!(rotated.is_rotated());
    assert!(!t().is_rotated());
    // 移動・落下は記録を解除する。
    for moved in [
        Mino::left_shift(rotated),
        Mino::right_shift(rotated),
        Mino::soft_drop(rotated),
        Mino::fall(rotated),
    ] {
        assert!(!moved.is_rotated());
    }
    // 回転を続けても、記録は残る。
    assert!(Mino::rotate_ccw(rotated).is_rotated());
}

#[test]
fn lock_down_confirms_and_reset_consumes_one_chance() {
    assert_eq!(t().count, LOCK_DOWN_COUNT);
    assert_eq!(Mino::lock_down(t()).count, 0);
    assert_eq!(Mino::reset_lock_down(t()).count, LOCK_DOWN_COUNT - 1);
    let spent = Mino { count: 0, ..t() };
    assert_eq!(Mino::reset_lock_down(spent).count, 0);
}

#[test]
fn lock_down_allows_exactly_fifteen_resets() {
    let mut mino = t();
    for _ in 0..LOCK_DOWN_RESETS {
        mino = Mino::reset_lock_down(mino);
        assert_ne!(mino.count, 0, "15回目までは確定しない");
    }
    // 16回目のやり直しで確定する。
    assert_eq!(Mino::reset_lock_down(mino).count, 0);
    assert_eq!(Mino::lock_down(mino).count, 0);
}

#[test]
fn moves_keep_state_and_hold_lock() {
    let held = Mino {
        state: MinoState::Hold,
        locked: true,
        ..t()
    };
    assert_eq!(Mino::soft_drop(held).state, MinoState::Hold);
    assert!(Mino::soft_drop(held).locked);
}

#[test]
fn mino_cells_are_imaginary() {
    let cell = t().cell();
    assert_eq!(cell, Complex::imaginary(MinoKind::T.id()));
    assert_eq!(cell.re, 0);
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
    let origin = Index { i: 0, j: 0 };
    for kind in MinoKind::ALL {
        let size = kind.shape().len();
        assert!(kind.shape().iter().all(|line| line.len() == size));
        for direction in [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ] {
            let mino = Mino {
                direction,
                ..Mino::new(kind, origin)
            };
            let cells: HashSet<_> = mino.cells().iter().map(|c| (c.i, c.j)).collect();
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
    let mino = Mino {
        direction: Direction::East,
        ..t()
    };
    let cells: HashSet<_> = mino.cells().iter().map(|c| (c.i - 2, c.j - 3)).collect();
    assert_eq!(cells, HashSet::from([(0, 1), (1, 1), (1, 2), (2, 1)]));
}
