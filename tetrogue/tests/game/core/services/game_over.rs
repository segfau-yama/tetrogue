use crate::fixtures::{board, mino};
use tetris_core::services::game_over::GameOverService;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, MinoKind};
use tetrogue::game::core::services::game_over::GameOverRule;

#[test]
fn ブロックアウトは出現したミノが盤面と重なるとき() {
    let blocked = board(&["....", ".#..", "...."], 1);
    let spawned = mino(MinoKind::T, 0, 0, Direction::North);
    assert!(<GameOverRule as GameOverService>::check_block_out(
        &spawned, &blocked
    ));
    let empty = Board::new(4, 2, 1);
    assert!(!<GameOverRule as GameOverService>::check_block_out(
        &spawned, &empty
    ));
}

#[test]
fn ロックアウトは固定したセルがすべて表示領域より上のとき() {
    let b = Board::new(10, 4, 4);
    let hidden = mino(MinoKind::O, 0, 3, Direction::North);
    assert!(<GameOverRule as GameOverService>::check_lock_out(
        &hidden, &b
    ));
    let visible = mino(MinoKind::O, 5, 3, Direction::North);
    assert!(!<GameOverRule as GameOverService>::check_lock_out(
        &visible, &b
    ));
}

#[test]
fn 表示領域にかかっていればロックアウトではない() {
    let b = Board::new(10, 4, 4);
    // O の上段(行 3)は隠し行、下段(行 4)は表示領域。
    let straddling = mino(MinoKind::O, 3, 3, Direction::North);
    assert!(!<GameOverRule as GameOverService>::check_lock_out(
        &straddling,
        &b
    ));
}

#[test]
fn ロックアウトの境界は隠し行の数で決まる() {
    let few = Board::new(10, 4, 2);
    let many = Board::new(10, 4, 6);
    let m = mino(MinoKind::O, 3, 3, Direction::North);
    assert!(!<GameOverRule as GameOverService>::check_lock_out(&m, &few));
    assert!(<GameOverRule as GameOverService>::check_lock_out(&m, &many));
}
