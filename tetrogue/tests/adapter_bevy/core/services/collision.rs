use crate::fixtures::{E, block, board, filled_except, mino};
use tetrogue::adapter_bevy::core::models::board::{Board, GARBAGE};
use tetrogue::adapter_bevy::core::models::mino::MinoKind;
use tetrogue::adapter_bevy::core::services::BevyCollisionService;
use tetrogue::tetris_core::services::collision::CollisionService;

fn collide(board: &Board, kind: MinoKind, i: i32, j: i32) -> bool {
    BevyCollisionService::check_collide(&mino(kind, i, j), board)
}

#[test]
fn collide_detects_walls_floor_and_ceiling() {
    let board = Board::new(4, 4, 0);
    // O の左端は行列の列 1 なので、j = -1 までは盤面に収まる。
    for (i, j, expected) in [
        (0, -1, false),
        (0, -2, true),
        (0, 1, false),
        (0, 2, true),
        (2, 0, false),
        (3, 0, true),
        (-1, 0, true),
    ] {
        assert_eq!(collide(&board, MinoKind::O, i, j), expected, "({i}, {j})");
    }
}

#[test]
#[rustfmt::skip]
fn collide_detects_overlap_with_locked_blocks() {
    let board = board([
        [E, E, E, E],
        [E, block(3), E, E],
        [E, E, E, E],
        [E, E, E, E],
    ]);
    assert!(collide(&board, MinoKind::I, 0, 0));
    assert!(!collide(&board, MinoKind::I, 1, 0));
    assert!(!collide(&board, MinoKind::I, 2, 0));
}

#[test]
fn garbage_blocks_collide_like_locked_minos() {
    let open = mino(MinoKind::I, 1, 0).cells();
    let blocked = filled_except(4, 4, &open);
    assert!(!BevyCollisionService::check_collide(
        &mino(MinoKind::I, 1, 0),
        &blocked
    ));
    let garbage = Board::from_rows(
        (0..4)
            .map(|i| vec![if i == 1 { block(GARBAGE) } else { E }; 4])
            .collect(),
        0,
    );
    assert!(BevyCollisionService::check_collide(
        &mino(MinoKind::I, 0, 0),
        &garbage
    ));
}

#[test]
fn a_mino_inside_a_tall_board_does_not_collide_above_the_visible_area() {
    let board = Board::new(10, 20, 20);
    // 隠し行も盤面の一部なので、行 0 までは動ける。
    assert!(!collide(&board, MinoKind::I, -1, 3));
    assert!(collide(&board, MinoKind::I, -2, 3));
    assert!(!collide(&board, MinoKind::I, 38, 3));
    assert!(collide(&board, MinoKind::I, 39, 3));
}
