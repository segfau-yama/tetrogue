use crate::fixtures::{board, mino};
use tetris_core::services::collision::CollisionService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Mino, MinoKind};
use tetrogue::game::core::services::collision::CollisionRule;

fn collide(mino: &Mino, board: &Board) -> bool {
    <CollisionRule as CollisionService>::check_collide(mino, board)
}

#[test]
fn 空の盤面の中なら接触しない() {
    let b = Board::new(10, 4, 0);
    assert!(!collide(&mino(MinoKind::T, 0, 3, Direction::North), &b));
    assert!(!collide(&mino(MinoKind::T, 2, 7, Direction::North), &b));
}

#[test]
fn 壁と床と天井は接触する() {
    let b = Board::new(10, 4, 0);
    assert!(collide(&mino(MinoKind::T, 0, -1, Direction::North), &b));
    assert!(collide(&mino(MinoKind::T, 0, 8, Direction::North), &b));
    assert!(collide(&mino(MinoKind::T, 3, 3, Direction::North), &b));
    assert!(collide(&mino(MinoKind::T, -1, 3, Direction::North), &b));
}

#[test]
fn 盤面の幅に合わせて右の壁が決まる() {
    let narrow = Board::new(5, 4, 0);
    assert!(!collide(
        &mino(MinoKind::T, 0, 2, Direction::North),
        &narrow
    ));
    assert!(collide(&mino(MinoKind::T, 0, 3, Direction::North), &narrow));
    let wide = Board::new(12, 4, 0);
    assert!(!collide(&mino(MinoKind::T, 0, 9, Direction::North), &wide));
}

#[test]
fn 固定済みのブロックと重なれば接触する() {
    let b = board(&["...", "..#", "..."], 0);
    assert!(collide(&mino(MinoKind::T, 0, 0, Direction::North), &b));
    assert!(!collide(
        &mino(MinoKind::T, 1, 0, Direction::North),
        &board(&["...", "...", "..."], 0)
    ));
}

#[test]
fn ブロックの隣は接触しない() {
    let b = board(&["....", "#...", "...."], 0);
    assert!(!collide(&mino(MinoKind::O, 0, 1, Direction::North), &b));
    assert!(!collide(&mino(MinoKind::T, 1, 0, Direction::North), &b));
}
