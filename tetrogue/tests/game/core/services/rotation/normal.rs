use crate::fixtures::{board, cells, mino};
use tetris_core::services::rotation::RotationService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, MinoKind};
use tetrogue::game::core::services::rotation::normal::NormalRotation;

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
