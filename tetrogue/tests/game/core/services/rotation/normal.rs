use crate::fixtures::{board, cells, empty_board, mino, open_only};
use std::time::Duration;
use tetris_core::services::rotation::RotationService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::core::services::rotation::normal::NormalRotation;
use tetrogue::game::core::services::rotation::srs::SrsRotation;

#[test]
fn 空きがあれば回転する() {
    let b = Board::new(10, 5, 1);
    let t = mino(MinoKind::T, 1, 3, Direction::North);
    assert_eq!(
        <NormalRotation as RotationService>::rotate_cw(t, &b).direction(),
        Direction::East
    );
    assert_eq!(
        <NormalRotation as RotationService>::rotate_ccw(t, &b).direction(),
        Direction::West
    );
    assert_eq!(
        <NormalRotation as RotationService>::rotate_half(t, &b).direction(),
        Direction::South
    );
}

#[test]
fn 床にふさがれると回転に失敗して元のミノを返す() {
    let b = Board::new(10, 3, 1);
    let i = mino(MinoKind::I, 1, 3, Direction::North);
    assert_eq!(<NormalRotation as RotationService>::rotate_cw(i, &b), i);
    assert_eq!(<NormalRotation as RotationService>::rotate_ccw(i, &b), i);
}

#[test]
fn 壁で回転に失敗し_壁蹴りもしない() {
    let b = Board::new(10, 5, 1);
    // 縦の I(列 0 に接している)を回すと、左の壁の外にはみ出す。
    let i = mino(MinoKind::I, 1, -2, Direction::East);
    assert_eq!(<NormalRotation as RotationService>::rotate_cw(i, &b), i);
    assert_eq!(<NormalRotation as RotationService>::rotate_ccw(i, &b), i);
    assert_eq!(<NormalRotation as RotationService>::rotate_half(i, &b), i);
}

#[test]
fn ブロックにふさがれると回転に失敗する() {
    let b = board(&["....", "....", "#...", "...."], 1);
    // 東向きの T が使う (3, 1) をふさぐ。
    let blocked = board(&["....", "....", "....", ".#.."], 1);
    let t = mino(MinoKind::T, 1, 0, Direction::North);
    assert_eq!(
        <NormalRotation as RotationService>::rotate_cw(t, &blocked),
        t
    );
    assert_eq!(
        <NormalRotation as RotationService>::rotate_cw(t, &b).direction(),
        Direction::East
    );
}

#[test]
fn 半回転は途中の向きが空いていなくても結果が空いていれば成功する() {
    let b = Board::new(10, 5, 1);
    let t = mino(MinoKind::T, 1, 3, Direction::North);
    let half = <NormalRotation as RotationService>::rotate_half(t, &b);
    assert_eq!(cells(&half), vec![(2, 3), (2, 4), (2, 5), (3, 4)]);
}

#[test]
fn srs_が壁蹴りで回る場面でも_通常の回転は蹴らずに失敗する() {
    let b = empty_board();
    // 東向きの T が左の壁際。時計回りは、その場では壁の外にはみ出す。
    let t = mino(MinoKind::T, 30, -1, Direction::East);
    assert_ne!(<SrsRotation as RotationService>::rotate_cw(t, &b), t);
    assert_eq!(<NormalRotation as RotationService>::rotate_cw(t, &b), t);
}

#[test]
fn 半回転は_4分の1回転を2回したものと同じ() {
    use tetris_core::logic::mino::MinoLogic;
    use tetrogue::game::core::services::logic::mino::MinoService;
    let start = mino(MinoKind::L, 30, 3, Direction::West);
    let twice = MinoService::rotate_cw(MinoService::rotate_cw(start));
    assert_eq!(
        <NormalRotation as RotationService>::rotate_half(start, &empty_board()),
        twice
    );
}

#[test]
fn 置けるところがなければどの回転も元のミノを返す() {
    // ロックダウンの状態と直前の回転を持つミノが、状態ごと変わらない。
    let start = Mino::new(
        MinoKind::T,
        Index { i: 30, j: 3 },
        Direction::North,
        MinoState::Move {
            count: 3,
            timer: Duration::from_millis(120),
            lock_time: Duration::from_millis(500),
            last_rotation: Some(Direction::West),
            lowest: 30,
            count_max: 3,
        },
    );
    let b = open_only(&start.cells());
    assert_eq!(
        <NormalRotation as RotationService>::rotate_cw(start, &b),
        start
    );
    assert_eq!(
        <NormalRotation as RotationService>::rotate_ccw(start, &b),
        start
    );
    assert_eq!(
        <NormalRotation as RotationService>::rotate_half(start, &b),
        start
    );
}
