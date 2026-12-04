use crate::fixtures::{BOTTOM, block, cells, edited, empty_board, mino};
use num_complex::Complex;
use tetris_core::models::mino::MinoModel;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::rotation::RotationService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind};
use tetrogue::game::core::services::collision::Collision;
use tetrogue::game::core::services::rotation::srs::SrsRotation;

fn cw(m: Mino, b: &Board) -> Mino {
    <SrsRotation as RotationService>::rotate_cw(m, b)
}

fn ccw(m: Mino, b: &Board) -> Mino {
    <SrsRotation as RotationService>::rotate_ccw(m, b)
}

/// 指定したセルをふさいだ空の盤面。
fn blocked(cells: &[(i32, i32)]) -> Board {
    edited(&empty_board(), |i, j, cell| {
        if cells.contains(&(i, j)) {
            block()
        } else {
            cell
        }
    })
}

#[test]
fn 空きがあればその場で回転する() {
    let b = empty_board();
    let t = mino(MinoKind::T, 30, 3, Direction::North);
    let rotated = cw(t, &b);
    assert_eq!(rotated.direction(), Direction::East);
    assert_eq!(rotated.index(), t.index());
    assert_eq!(ccw(t, &b).direction(), Direction::West);
}

#[test]
fn 横にふさがれた_t_は右へ蹴る() {
    // 東向きの T(縦棒が列 4、出っ張りが列 5)。北向きに戻す(反時計回り)と、列 3 を使う。
    let t = mino(MinoKind::T, 30, 3, Direction::East);
    let b = blocked(&[(31, 3)]);
    let rotated = ccw(t, &b);
    assert_eq!(rotated.direction(), Direction::North);
    // R→0 の2番目の候補 (+1, 0): 右へ1マス。
    assert_eq!(rotated.index(), Index { i: 30, j: 4 });
}

#[test]
fn 床に接した_t_は上へ蹴る() {
    // 北向きの T が床の上(最下段とその上の段)にある。東向きにすると、床の下にはみ出す。
    let t = mino(MinoKind::T, BOTTOM - 1, 3, Direction::North);
    let rotated = cw(t, &empty_board());
    assert_eq!(rotated.direction(), Direction::East);
    // 0→R の3番目の候補 (-1, +1): 左へ1マス、上へ1マス(行は減る)。2番目の (-1, 0) は床にふさがれる。
    assert_eq!(
        rotated.index(),
        Index {
            i: BOTTOM - 2,
            j: 2
        }
    );
}

#[test]
fn 五番目の候補まで試す() {
    // 北→東 の候補 (0,0)・(-1,0)・(-1,+1)・(0,-2)・(-1,-2) のうち、最初の4つをふさぎ、5番目 (左へ1、下へ2) だけを空ける。
    let t = mino(MinoKind::T, 30, 4, Direction::North);
    let b = blocked(&[(31, 6), (31, 4), (33, 6)]);
    let rotated = cw(t, &b);
    assert_eq!(rotated.direction(), Direction::East);
    assert_eq!(rotated.index(), Index { i: 32, j: 3 });
}

#[test]
fn すべての候補がふさがれると回転しない() {
    let t = mino(MinoKind::T, 30, 4, Direction::North);
    let b = blocked(&[(31, 6), (31, 4), (33, 6), (34, 4)]);
    assert_eq!(cw(t, &b), t);
}

#[test]
fn 縦の_i_は壁から離れるように蹴る() {
    // 縦の I(列 9 に接している)を時計回りに回す。その場では右の壁の外にはみ出す。
    let i = mino(MinoKind::I, 30, 7, Direction::East);
    let rotated = cw(i, &empty_board());
    assert_eq!(rotated.direction(), Direction::South);
    // R→2 の2番目の候補 (-1, 0): 左へ1マス。
    assert_eq!(rotated.index(), Index { i: 30, j: 6 });
    assert_eq!(cells(&rotated), vec![(32, 6), (32, 7), (32, 8), (32, 9)]);
}

#[test]
fn i_は左の壁の外にはみ出す回転を蹴る() {
    // 縦の I が左の壁に接している(列 0。形の左上は列 -2)。時計回りに回すと、南向きで列 -2〜1。
    let i = mino(MinoKind::I, 30, -2, Direction::East);
    let rotated = cw(i, &empty_board());
    assert_eq!(rotated.direction(), Direction::South);
    // R→2 の候補 (-1,0)・(+2,0): 右へ2マスで収まる。
    assert_eq!(rotated.index(), Index { i: 30, j: 0 });
}

#[test]
fn o_は回転してもその場() {
    let o = mino(MinoKind::O, 30, 3, Direction::North);
    let rotated = cw(o, &empty_board());
    assert_eq!(rotated.index(), o.index());
}

#[test]
fn 半回転は壁蹴りをしない() {
    let b = empty_board();
    let t = mino(MinoKind::T, 30, 3, Direction::North);
    let half = <SrsRotation as RotationService>::rotate_half(t, &b);
    assert_eq!(half.direction(), Direction::South);
    assert_eq!(half.index(), t.index());
    // 南向きの T は、行 (index.i + 2) の中央を使う。そこをふさぐと、蹴らずに失敗する。
    let blocked = blocked(&[(32, 4)]);
    assert_eq!(
        <SrsRotation as RotationService>::rotate_half(t, &blocked),
        t
    );
}

type Kicks = [(i32, i32); 5];

/// ガイドラインの SRS の壁蹴りの表(x は右、y は上が正)。`(回転前, 回転後, 候補)`。J・L・S・T・Z 共通。
#[rustfmt::skip]
const JLSTZ: [(Direction, Direction, Kicks); 8] = {
    use Direction::{East as R, North as O, South as T, West as L};
    [
        (O, R, [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)]),
        (R, O, [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)]),
        (R, T, [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)]),
        (T, R, [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)]),
        (T, L, [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)]),
        (L, T, [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)]),
        (L, O, [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)]),
        (O, L, [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)]),
    ]
};

/// I の表。
#[rustfmt::skip]
const I: [(Direction, Direction, Kicks); 8] = {
    use Direction::{East as R, North as O, South as T, West as L};
    [
        (O, R, [(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)]),
        (R, O, [(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)]),
        (R, T, [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)]),
        (T, R, [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)]),
        (T, L, [(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)]),
        (L, T, [(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)]),
        (L, O, [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)]),
        (O, L, [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)]),
    ]
};

/// 表のすべての組・候補について、その候補だけが空いている盤面で、その候補の位置に回ることを確かめる。
fn check_table(kind: MinoKind, table: &[(Direction, Direction, Kicks)]) {
    for &(from, to, kicks) in table {
        let m = mino(kind, 30, 4, from);
        // 時計回りか、反時計回りか。
        let clockwise = <Mino as MinoModel>::rotate_cw(m).direction() == to;
        let rotated = if clockwise {
            <Mino as MinoModel>::rotate_cw(m)
        } else {
            <Mino as MinoModel>::rotate_ccw(m)
        };
        assert_eq!(rotated.direction(), to);
        for (k, &(x, y)) in kicks.iter().enumerate() {
            // 行は下が正なので、y は引く。
            let target = Index {
                i: rotated.index().i - y,
                j: rotated.index().j + x,
            };
            // k 番目と、それより後の候補のセルを空け、前の候補はふさぐ(置けないことを確かめる)。
            let candidate = |&(x, y): &(i32, i32)| {
                Mino::new(
                    kind,
                    Index {
                        i: rotated.index().i - y,
                        j: rotated.index().j + x,
                    },
                    to,
                    rotated.state(),
                )
            };
            // 前の候補は、k 番目と重ならないセルを1つふさぐ(後の候補と重なるセルが空いたままだと、前の候補が置けてしまうため)。
            let target_cells = candidate(&(x, y)).cells();
            let blocked = kicks[..k]
                .iter()
                .map(|earlier| {
                    candidate(earlier)
                        .cells()
                        .into_iter()
                        .find(|cell| !target_cells.contains(cell))
                        .expect("候補ごとにセルの位置が違う")
                })
                .collect::<Vec<_>>();
            let open = kicks[k..]
                .iter()
                .flat_map(|kick| candidate(kick).cells())
                .filter(|cell| !blocked.contains(cell))
                .collect::<Vec<_>>();
            let b = edited(&empty_board(), |i, j, _| {
                if open.contains(&Index { i, j }) {
                    Complex::ZERO
                } else {
                    block()
                }
            });
            for earlier in &kicks[..k] {
                assert!(
                    Collision::check_collide(&candidate(earlier), &b),
                    "{kind:?} {from:?}->{to:?} の {}番目より前の候補 {earlier:?} が置ける",
                    k + 1
                );
            }
            let result = if clockwise { cw(m, &b) } else { ccw(m, &b) };
            assert_eq!(
                result.index(),
                target,
                "{kind:?} {from:?}->{to:?} の {}番目の候補 ({x}, {y})",
                k + 1
            );
            assert_eq!(result.direction(), to);
        }
    }
}

#[test]
fn j_l_s_t_z_の壁蹴りは表のすべての候補どおり() {
    for kind in [
        MinoKind::J,
        MinoKind::L,
        MinoKind::S,
        MinoKind::T,
        MinoKind::Z,
    ] {
        check_table(kind, &JLSTZ);
    }
}

#[test]
fn i_の壁蹴りは表のすべての候補どおり() {
    check_table(MinoKind::I, &I);
}

/// 指定したセルをふさいだ空の盤面。
fn tst_board(blocks: &[(i32, i32)]) -> Board {
    edited(&empty_board(), |i, j, cell| {
        if blocks.contains(&(i, j)) {
            block()
        } else {
            cell
        }
    })
}

#[test]
fn tst_は北から東へ回して_5番目の候補で穴に入る() {
    // 左の壁(列 3、行 33〜37)、かぶさり (33, 4)、出っ張り側の (35, 5)・(37, 5)。縦穴は列 4(行 35〜37)。
    // 北→東の候補 (0,0)・(-1,0)・(-1,+1)・(0,-2) は、順にふさがれ、5番目 (-1,-2)(左へ1、下へ2)で入る。
    let b = tst_board(&[
        (33, 3),
        (34, 3),
        (35, 3),
        (36, 3),
        (37, 3),
        (33, 4),
        (35, 5),
        (37, 5),
    ]);
    let t = mino(MinoKind::T, 33, 4, Direction::North);
    let east = <Mino as MinoModel>::rotate_cw(t);
    for (x, y) in [(0, 0), (-1, 0), (-1, 1), (0, -2)] {
        let candidate = Mino::new(
            MinoKind::T,
            Index {
                i: east.index().i - y,
                j: east.index().j + x,
            },
            Direction::East,
            east.state(),
        );
        assert!(Collision::check_collide(&candidate, &b), "({x}, {y})");
    }
    let rotated = cw(t, &b);
    assert_eq!(rotated.direction(), Direction::East);
    assert_eq!(rotated.index(), Index { i: 35, j: 3 });
    assert_eq!(cells(&rotated), vec![(35, 4), (36, 4), (36, 5), (37, 4)]);
}

#[test]
fn tst_の左右反転は北から西へ回して_5番目の候補で穴に入る() {
    // 右の壁(列 7、行 33〜37)、かぶさり (33, 6)、出っ張り側の (35, 5)。縦穴は列 6(行 35〜37)。
    // 北→西の候補 (0,0)・(+1,0)・(+1,+1)・(0,-2) は、順にふさがれ、5番目 (+1,-2)(右へ1、下へ2)で入る。
    let b = tst_board(&[
        (33, 7),
        (34, 7),
        (35, 7),
        (36, 7),
        (37, 7),
        (33, 6),
        (35, 5),
    ]);
    let t = mino(MinoKind::T, 33, 4, Direction::North);
    let west = <Mino as MinoModel>::rotate_ccw(t);
    for (x, y) in [(0, 0), (1, 0), (1, 1), (0, -2)] {
        let candidate = Mino::new(
            MinoKind::T,
            Index {
                i: west.index().i - y,
                j: west.index().j + x,
            },
            Direction::West,
            west.state(),
        );
        assert!(Collision::check_collide(&candidate, &b), "({x}, {y})");
    }
    let rotated = ccw(t, &b);
    assert_eq!(rotated.direction(), Direction::West);
    assert_eq!(rotated.index(), Index { i: 35, j: 5 });
    assert_eq!(cells(&rotated), vec![(35, 6), (36, 5), (36, 6), (37, 6)]);
}
