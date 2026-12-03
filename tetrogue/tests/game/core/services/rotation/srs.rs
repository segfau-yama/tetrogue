use crate::fixtures::{BOTTOM, block, cells, edited, empty_board, mino};
use tetris_core::services::rotation::RotationService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind};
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
