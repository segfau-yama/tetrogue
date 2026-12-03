use crate::fixtures::{E, MOVE, block, facing, filled_except, lock_down_of};
use Direction::{East, North, South, West};
use tetrogue::adapter_bevy::core::models::board::Board;
use tetrogue::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::adapter_bevy::core::services::{
    BevyCollisionService, BevyNormalRotationService, BevySuperRotationService,
};
use tetrogue::tetris_core::models::mino::MinoModel;
use tetrogue::tetris_core::services::collision::CollisionService;
use tetrogue::tetris_core::services::rotation::RotationService;

type Kicks = [(i32, i32); 5];

/// J・L・S・T・Z の壁蹴りの表。(回転前, 回転後, 候補)。x は右が正、y は上が正。
const JLSTZ: [(Direction, Direction, Kicks); 8] = [
    (North, East, [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)]),
    (East, North, [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)]),
    (East, South, [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)]),
    (South, East, [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)]),
    (South, West, [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)]),
    (West, South, [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)]),
    (West, North, [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)]),
    (North, West, [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)]),
];

/// I の壁蹴りの表。
const I_KICKS: [(Direction, Direction, Kicks); 8] = [
    (North, East, [(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)]),
    (East, North, [(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)]),
    (East, South, [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)]),
    (South, East, [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)]),
    (South, West, [(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)]),
    (West, South, [(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)]),
    (West, North, [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)]),
    (North, West, [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)]),
];

fn collide(board: &Board, mino: &Mino) -> bool {
    BevyCollisionService::check_collide(mino, board)
}

fn is_clockwise(from: Direction, to: Direction) -> bool {
    to == match from {
        North => East,
        East => South,
        South => West,
        West => North,
    }
}

#[test]
fn kick_tables_are_negated_when_rotating_back() {
    for table in [JLSTZ, I_KICKS] {
        for (from, to, kicks) in table {
            let (_, _, back) = table
                .iter()
                .find(|&&(f, t, _)| f == to && t == from)
                .expect("逆向きの回転がある");
            let negated = back.map(|(dx, dy)| (-dx, -dy));
            assert_eq!(kicks, negated, "{from:?}->{to:?}");
        }
    }
}

/// 表の候補ごとに、その位置だけが空いている盤面を作り、`rotate_cw` / `rotate_ccw` がその位置を選ぶことを確かめる。
fn check_table(kind: MinoKind, table: [(Direction, Direction, Kicks); 8]) {
    for (from, to, kicks) in table {
        for (n, &(dx, dy)) in kicks.iter().enumerate() {
            let start = facing(kind, 8, 8, from);
            let clockwise = is_clockwise(from, to);
            let rotated = if clockwise {
                <Mino as MinoModel>::rotate_cw(start)
            } else {
                <Mino as MinoModel>::rotate_ccw(start)
            };
            let landed = Mino::new(
                kind,
                Index {
                    i: rotated.index().i - dy,
                    j: rotated.index().j + dx,
                },
                rotated.direction(),
                rotated.state(),
            );
            // n 番目の位置だけを空ける。それ以前の候補は塞がっている。
            let board = filled_except(20, 20, &landed.cells());
            let kicked = if clockwise {
                BevySuperRotationService::rotate_cw(start, &board)
            } else {
                BevySuperRotationService::rotate_ccw(start, &board)
            };
            assert_eq!(kicked, landed, "{kind:?} {from:?}->{to:?} #{n}");
            assert!(!collide(&board, &kicked));
        }
    }
}

#[test]
fn super_rotation_tries_every_table_candidate() {
    check_table(MinoKind::T, JLSTZ);
    check_table(MinoKind::I, I_KICKS);
}

#[test]
fn both_rules_keep_a_rotation_that_already_fits_and_record_it() {
    let board = Board::new(6, 6, 0);
    let start = facing(MinoKind::T, 2, 2, North);
    let plain_cw = <Mino as MinoModel>::rotate_cw(start);
    let plain_ccw = <Mino as MinoModel>::rotate_ccw(start);
    assert_eq!(BevySuperRotationService::rotate_cw(start, &board), plain_cw);
    assert_eq!(
        BevyNormalRotationService::rotate_cw(start, &board),
        plain_cw
    );
    assert_eq!(
        BevySuperRotationService::rotate_ccw(start, &board),
        plain_ccw
    );
    assert_eq!(
        BevyNormalRotationService::rotate_ccw(start, &board),
        plain_ccw
    );
    assert_eq!(lock_down_of(&plain_cw).2, Some(North));
}

#[test]
fn o_does_not_kick() {
    let start = facing(MinoKind::O, 2, 2, North);
    let board = filled_except(6, 6, &start.cells());
    // O は回しても同じマスなので、その場で置ける。
    for rotated in [
        BevySuperRotationService::rotate_cw(start, &board),
        BevyNormalRotationService::rotate_cw(start, &board),
    ] {
        assert_eq!(rotated.index(), start.index());
        assert_eq!(rotated.direction(), East);
    }
}

#[test]
fn super_rotation_kicks_off_the_wall_and_records_the_rotation() {
    // 東向きの T が左壁際。時計回りは、壁蹴りで回れる。
    let board = Board::new(6, 6, 0);
    let start = facing(MinoKind::T, 2, -1, East);
    let rotated = BevySuperRotationService::rotate_cw(start, &board);
    assert_ne!(rotated, start);
    assert_eq!(rotated.direction(), South);
    assert_eq!(lock_down_of(&rotated).2, Some(East));
    assert!(!collide(&board, &rotated));
}

#[test]
fn normal_rotation_does_not_kick_where_super_rotation_does() {
    let board = Board::new(6, 6, 0);
    let start = facing(MinoKind::T, 2, -1, East);
    assert_ne!(BevySuperRotationService::rotate_cw(start, &board), start);
    assert_eq!(BevyNormalRotationService::rotate_cw(start, &board), start);
}

#[test]
fn both_rules_return_the_original_mino_when_nothing_fits() {
    let start = Mino::new(
        MinoKind::T,
        Index { i: 2, j: 2 },
        North,
        MinoState::Move {
            count: 3,
            timer: std::time::Duration::from_millis(120),
            last_rotation: Some(West),
        },
    );
    let board = filled_except(6, 6, &start.cells());
    for rotated in [
        BevySuperRotationService::rotate_cw(start, &board),
        BevySuperRotationService::rotate_ccw(start, &board),
        BevySuperRotationService::rotate_half(start, &board),
        BevyNormalRotationService::rotate_cw(start, &board),
        BevyNormalRotationService::rotate_ccw(start, &board),
        BevyNormalRotationService::rotate_half(start, &board),
    ] {
        assert_eq!(rotated, start);
    }
}

#[test]
fn normal_rotation_rotates_in_three_directions_when_space_is_free() {
    let board = Board::new(6, 6, 0);
    let start = facing(MinoKind::T, 2, 2, North);
    assert_eq!(
        BevyNormalRotationService::rotate_cw(start, &board).direction(),
        East
    );
    assert_eq!(
        BevyNormalRotationService::rotate_ccw(start, &board).direction(),
        West
    );
    let half = BevyNormalRotationService::rotate_half(start, &board);
    assert_eq!(half.direction(), South);
    assert!(lock_down_of(&half).2.is_some());
}

#[test]
fn super_rotation_half_turn_does_not_kick() {
    let board = Board::new(6, 6, 0);
    let free = facing(MinoKind::T, 2, 2, North);
    let half = BevySuperRotationService::rotate_half(free, &board);
    assert_eq!((half.direction(), half.index()), (South, free.index()));
    assert!(lock_down_of(&half).2.is_some());
    // 回転後のマスが塞がっているとき、ずらせば置けても、180度回転は壁蹴りで救わない。
    let twice = <Mino as MinoModel>::rotate_cw(<Mino as MinoModel>::rotate_cw(free));
    let cell = twice
        .cells()
        .into_iter()
        .find(|c| !free.cells().contains(c))
        .unwrap();
    let rows = (0..6)
        .map(|i| {
            (0..6)
                .map(|j| {
                    if (i, j) == (cell.i, cell.j) {
                        block(1)
                    } else {
                        E
                    }
                })
                .collect()
        })
        .collect();
    let blocked = Board::from_rows(rows, 0);
    assert_eq!(BevySuperRotationService::rotate_half(free, &blocked), free);
}

#[test]
fn half_turn_is_two_quarter_turns_in_both_rules() {
    let board = Board::new(6, 6, 0);
    let start = facing(MinoKind::L, 2, 2, West);
    let twice = <Mino as MinoModel>::rotate_cw(<Mino as MinoModel>::rotate_cw(start));
    assert_eq!(BevyNormalRotationService::rotate_half(start, &board), twice);
    assert_eq!(BevySuperRotationService::rotate_half(start, &board), twice);
    assert_eq!(
        twice.state(),
        MinoState::Move {
            count: 16,
            timer: std::time::Duration::from_millis(500),
            last_rotation: Some(North)
        }
    );
    assert_ne!(twice.state(), MOVE);
}

#[test]
fn rotation_services_ignore_locked_cells_only_when_they_do_not_overlap() {
    // 回転後のマスに固定ブロックが1つでもあれば、通常の回転は回らない。
    let start = facing(MinoKind::T, 2, 2, North);
    let rotated = <Mino as MinoModel>::rotate_cw(start);
    let cell = rotated
        .cells()
        .into_iter()
        .find(|c| !start.cells().contains(c))
        .unwrap();
    let rows = (0..6)
        .map(|i| {
            (0..6)
                .map(|j| {
                    if (i, j) == (cell.i, cell.j) {
                        block(1)
                    } else {
                        E
                    }
                })
                .collect()
        })
        .collect();
    let board = Board::from_rows(rows, 0);
    assert_eq!(BevyNormalRotationService::rotate_cw(start, &board), start);
}
