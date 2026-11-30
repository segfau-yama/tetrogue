use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::services::BevySuperRotationService;
use crate::tetris_core::models::mino::MinoService;
use crate::tetris_core::services::rotation::RotationService;
use Direction::{East, North, South, West};

const E: Cell = Cell::Empty;
const X: Cell = Cell::Mino(MinoKind::J);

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

fn board(cells: [[Cell; 6]; 6]) -> Board {
    Board {
        cells: cells.map(Vec::from).to_vec(),
        ..Board::new(6, 6, 0)
    }
}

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

#[test]
fn rotation_tries_kicks_in_table_order() {
    let tables = [
        (MinoKind::J, JLSTZ),
        (MinoKind::L, JLSTZ),
        (MinoKind::S, JLSTZ),
        (MinoKind::T, JLSTZ),
        (MinoKind::Z, JLSTZ),
        (MinoKind::I, I_KICKS),
    ];
    for (kind, table) in tables {
        for (from, to, kicks) in table {
            let start = mino(kind, 3, 3, from);
            let rotate: fn(&Board, Mino) -> Mino = if MinoService::rotate_cw(start).direction == to
            {
                BevySuperRotationService::rotate_cw
            } else {
                BevySuperRotationService::rotate_ccw
            };
            for (k, (dx, dy)) in kicks.into_iter().enumerate() {
                // k 番目の候補だけが置ける盤面なら、k 番目で成功する。
                let target = mino(kind, 3 - dy, 3 + dx, to);
                let board = filled_except(10, 10, &target.cells());
                assert_eq!(
                    rotate(&board, start),
                    target,
                    "{kind:?} {from:?}->{to:?} 候補{k}"
                );
            }
        }
    }
}

#[test]
fn four_rotations_return_to_start() {
    let board = Board::new(10, 10, 0);
    for kind in MinoKind::ALL {
        let start = mino(kind, 3, 3, North);
        let cw = (0..4).fold(start, |m, _| BevySuperRotationService::rotate_cw(&board, m));
        let ccw = (0..4).fold(start, |m, _| {
            BevySuperRotationService::rotate_ccw(&board, m)
        });
        assert_eq!(cw, start, "{kind:?} 時計回り");
        assert_eq!(ccw, start, "{kind:?} 反時計回り");
    }
}

#[test]
fn t_kicks_off_left_wall_on_second_candidate() {
    // 東向きの T が左壁際。南向きにすると壁にめり込むので、右に1マスずれる。
    let result =
        BevySuperRotationService::rotate_cw(&Board::new(6, 6, 0), mino(MinoKind::T, 2, -1, East));
    assert_eq!(result, mino(MinoKind::T, 2, 0, South));
}

#[test]
fn t_kicks_off_right_wall_on_second_candidate() {
    // 西向きの T が右壁際。北向きにすると壁にめり込むので、左に1マスずれる。
    let result =
        BevySuperRotationService::rotate_cw(&Board::new(6, 6, 0), mino(MinoKind::T, 2, 4, West));
    assert_eq!(result, mino(MinoKind::T, 2, 3, North));
}

#[test]
fn t_kicks_off_floor_on_third_candidate() {
    // 床に接した北向きの T。東向きにすると床を越えるので、左に1マス、上に1マスずれる。
    let result =
        BevySuperRotationService::rotate_cw(&Board::new(6, 6, 0), mino(MinoKind::T, 4, 2, North));
    assert_eq!(result, mino(MinoKind::T, 3, 1, East));
}

#[test]
#[rustfmt::skip]
fn t_spin_double_uses_fifth_candidate() {
    // 北向きの T(行 0〜1、列 2〜4)を時計回りに回す。
    // 候補1〜4はそれぞれ、その場・(0,2)の固定ブロック・上端の外・(2,3)の固定ブロックで置けず、
    // 5番目の (-1,-2)(左に1、下に2)で東向きが収まる。
    let board = board([
        [E, E, X, E, E, E],
        [E, E, E, E, E, E],
        [E, E, E, X, E, E],
        [E, X, E, E, X, E],
        [E, X, E, X, E, E],
        [E, E, E, E, E, E],
    ]);
    let result = BevySuperRotationService::rotate_cw(&board, mino(MinoKind::T, 0, 2, North));
    assert_eq!(result, mino(MinoKind::T, 2, 1, East));
}

#[test]
fn i_kicks_off_left_wall_on_third_candidate() {
    // 東向きの I が左壁際。南向きにすると壁にめり込むので、右に2マスずれる。
    let result =
        BevySuperRotationService::rotate_cw(&Board::new(6, 6, 0), mino(MinoKind::I, 1, -2, East));
    assert_eq!(result, mino(MinoKind::I, 1, 0, South));
}

#[test]
fn i_kicks_off_right_wall_on_third_candidate() {
    // 西向きの I が右壁際。北向きにすると壁にめり込むので、左に2マスずれる。
    let result =
        BevySuperRotationService::rotate_cw(&Board::new(6, 6, 0), mino(MinoKind::I, 1, 3, West));
    assert_eq!(result, mino(MinoKind::I, 1, 1, North));
}

#[test]
fn i_kicks_off_floor_on_fifth_candidate() {
    // 床に接した北向きの I。東向きにすると床を越えるので、右に1、上に2ずれる。
    let result =
        BevySuperRotationService::rotate_cw(&Board::new(6, 6, 0), mino(MinoKind::I, 4, 0, North));
    assert_eq!(result, mino(MinoKind::I, 2, 1, East));
}

#[test]
#[rustfmt::skip]
fn i_kicks_around_locked_block_on_second_candidate() {
    // その場の東向きは (2,2) の固定ブロックに当たるので、左に2マスずれる。
    let board = board([
        [E, E, E, E, E, E],
        [E, E, E, E, E, E],
        [E, E, X, E, E, E],
        [E, E, E, E, E, E],
        [E, E, E, E, E, E],
        [E, E, E, E, E, E],
    ]);
    let result = BevySuperRotationService::rotate_cw(&board, mino(MinoKind::I, 0, 0, North));
    assert_eq!(result, mino(MinoKind::I, 0, -2, East));
}

#[test]
fn rotation_keeps_mino_when_no_candidate_fits() {
    // 北向きの T の4マス(行 2〜3、列 1〜3)だけが空いている盤面。
    let open = mino(MinoKind::T, 2, 1, North).cells();
    let board = filled_except(6, 6, &open);
    let start = mino(MinoKind::T, 2, 1, North);
    assert_eq!(BevySuperRotationService::rotate_cw(&board, start), start);
    assert_eq!(BevySuperRotationService::rotate_ccw(&board, start), start);
}

#[test]
fn rotation_rejects_candidates_above_the_top() {
    // 3番目の候補(左に1、上に1ずれる)は行 -1 にはみ出すので置けない。ほかの候補は固定ブロックで置けない。
    let start = mino(MinoKind::T, 0, 1, North);
    let above_top = mino(MinoKind::T, -1, 0, East);
    let open: Vec<Index> = above_top.cells().into_iter().filter(|c| c.i >= 0).collect();
    let board = filled_except(6, 6, &open);
    assert_eq!(BevySuperRotationService::rotate_cw(&board, start), start);
}

#[test]
fn o_mino_keeps_its_position() {
    let board = Board::new(6, 6, 0);
    for j in [-1, 2, 3] {
        let start = mino(MinoKind::O, 2, j, North);
        let cw = BevySuperRotationService::rotate_cw(&board, start);
        let ccw = BevySuperRotationService::rotate_ccw(&board, start);
        assert_eq!(cw.index, start.index);
        assert_eq!(ccw.index, start.index);
        assert_eq!(cw.cells(), start.cells());
        assert_eq!(ccw.cells(), start.cells());
    }
}

#[test]
fn half_rotation_turns_when_it_fits() {
    let result =
        BevySuperRotationService::rotate_half(&Board::new(6, 6, 0), mino(MinoKind::T, 2, 2, North));
    assert_eq!(result, mino(MinoKind::T, 2, 2, South));
}

#[test]
fn half_rotation_does_not_kick_near_wall() {
    // 東向きの T が左壁際。西向きにすると壁にめり込み、壁蹴りもしないので、そのまま返る。
    let start = mino(MinoKind::T, 2, -1, East);
    assert_eq!(
        BevySuperRotationService::rotate_half(&Board::new(6, 6, 0), start),
        start
    );
}
