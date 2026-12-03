use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::services::{
    BevyCollisionService, BevyNormalRotationService, BevySuperRotationService,
};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::rotation::RotationService;
use Direction::{East, North, South, West};

const E: Complex = Complex::ZERO;
const X: Complex = Complex::real(6);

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

/// `open` のマス以外をすべて固定済みにした盤面。
fn filled_except(width: usize, height: usize, open: &[Index]) -> Board {
    let cells = (0..height as i32)
        .map(|i| {
            (0..width as i32)
                .map(|j| if open.contains(&Index { i, j }) { E } else { X })
                .collect()
        })
        .collect();
    Board {
        cells,
        ..Board::new(width, height, 0)
    }
}

fn mino(kind: MinoKind, i: i32, j: i32, direction: Direction) -> Mino {
    Mino {
        direction,
        ..Mino::new(kind, Index { i, j })
    }
}

fn collide(board: &Board, mino: &Mino) -> bool {
    BevyCollisionService::check_collide(mino, board)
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

/// 表の候補ごとに、その位置だけが空いている盤面を作り、`super_rotation` がその位置を選ぶことを確かめる。
fn check_table(kind: MinoKind, table: [(Direction, Direction, Kicks); 8]) {
    for (from, to, kicks) in table {
        for (n, &(dx, dy)) in kicks.iter().enumerate() {
            // 先頭の候補は、その場。それ以前の候補は塞がっているので、n 番目だけを空ける。
            let start = mino(kind, 8, 8, from);
            let rotated = if to
                == match from {
                    North => East,
                    East => South,
                    South => West,
                    West => North,
                } {
                <Mino as MinoModel>::rotate_cw(start)
            } else {
                <Mino as MinoModel>::rotate_ccw(start)
            };
            let landed = Mino {
                index: Index {
                    i: rotated.index.i - dy,
                    j: rotated.index.j + dx,
                },
                ..rotated
            };
            let open: Vec<Index> = landed.cells();
            let board = filled_except(20, 20, &open);
            let kicked = BevySuperRotationService::super_rotation(rotated, &board);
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
fn super_rotation_keeps_a_rotation_that_already_fits() {
    let board = Board::new(6, 6, 0);
    let rotated = <Mino as MinoModel>::rotate_cw(mino(MinoKind::T, 2, 2, North));
    assert_eq!(
        BevySuperRotationService::super_rotation(rotated, &board),
        rotated
    );
}

#[test]
fn super_rotation_returns_the_rotated_mino_when_nothing_fits() {
    let start = mino(MinoKind::T, 2, 2, North);
    let board = filled_except(6, 6, &start.cells());
    let rotated = <Mino as MinoModel>::rotate_cw(start);
    let result = BevySuperRotationService::super_rotation(rotated, &board);
    assert_eq!(result, rotated);
    assert!(collide(&board, &result));
}

#[test]
fn super_rotation_without_a_rotation_changes_nothing() {
    let board = Board::new(6, 6, 0);
    let mino = mino(MinoKind::T, 2, -1, East);
    assert_eq!(BevySuperRotationService::super_rotation(mino, &board), mino);
}

#[test]
fn o_does_not_kick() {
    let start = mino(MinoKind::O, 2, 2, North);
    let board = filled_except(6, 6, &start.cells());
    // O は回しても同じマスなので、その場で置ける。
    let rotated = BevySuperRotationService::rotate_cw(&board, start);
    assert_eq!(rotated.index, start.index);
    assert_eq!(rotated.direction, East);
}

#[test]
fn rotate_cw_kicks_off_the_wall_and_records_the_rotation() {
    // 東向きの T が左壁際。時計回りは、壁蹴りで回れる。
    let board = Board::new(6, 6, 0);
    let start = mino(MinoKind::T, 2, -1, East);
    let rotated = BevySuperRotationService::rotate_cw(&board, start);
    assert_ne!(rotated, start);
    assert_eq!(rotated.direction, South);
    assert_eq!(rotated.last_rotation, Some(East));
    assert!(!collide(&board, &rotated));
}

#[test]
fn rotate_returns_the_original_mino_when_nothing_fits() {
    let start = Mino {
        last_rotation: Some(West),
        ..mino(MinoKind::T, 2, 2, North)
    };
    let board = filled_except(6, 6, &start.cells());
    for rotated in [
        BevySuperRotationService::rotate_cw(&board, start),
        BevySuperRotationService::rotate_ccw(&board, start),
        BevySuperRotationService::rotate_half(&board, start),
        BevyNormalRotationService::rotate_cw(&board, start),
    ] {
        assert_eq!(rotated, start);
    }
}

#[test]
fn normal_rotation_rotates_in_three_directions_when_space_is_free() {
    let board = Board::new(6, 6, 0);
    let start = mino(MinoKind::T, 2, 2, North);
    assert_eq!(
        BevyNormalRotationService::rotate_cw(&board, start).direction,
        East
    );
    assert_eq!(
        BevyNormalRotationService::rotate_ccw(&board, start).direction,
        West
    );
    let half = BevyNormalRotationService::rotate_half(&board, start);
    assert_eq!((half.direction, half.last_rotation), (South, Some(North)));
}

#[test]
fn normal_rotation_does_not_kick_where_super_rotation_does() {
    let board = Board::new(6, 6, 0);
    let start = mino(MinoKind::T, 2, -1, East);
    assert_ne!(BevySuperRotationService::rotate_cw(&board, start), start);
    assert_eq!(BevyNormalRotationService::rotate_cw(&board, start), start);
}
