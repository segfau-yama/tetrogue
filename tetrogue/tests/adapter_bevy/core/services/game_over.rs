use crate::fixtures::{E, block, mino};
use tetrogue::adapter_bevy::core::models::board::Board;
use tetrogue::adapter_bevy::core::models::mino::MinoKind;
use tetrogue::adapter_bevy::core::services::BevyGameOverService;
use tetrogue::tetris_core::services::game_over::GameOverService;

#[test]
fn block_out_when_the_spawned_mino_overlaps_blocks() {
    let spawned = mino(MinoKind::T, 19, 3);
    let empty = Board::new(10, 20, 20);
    assert!(!BevyGameOverService::check_block_out(&spawned, &empty));
    // T は出現位置の次の行(行 20)の列 4 を使う。
    let rows = (0..40)
        .map(|i| {
            (0..10)
                .map(|j| if (i, j) == (20, 4) { block(1) } else { E })
                .collect()
        })
        .collect();
    let blocked = Board::from_rows(rows, 20);
    assert!(BevyGameOverService::check_block_out(&spawned, &blocked));
}

#[test]
fn lock_out_when_every_cell_is_above_the_visible_area() {
    let board = Board::new(10, 20, 20);
    // 隠し行は 0〜19。T の行列の上端が行 18 のとき、セルは行 18 と 19 にある。
    let hidden = mino(MinoKind::T, 18, 3);
    assert!(BevyGameOverService::check_lock_out(&hidden, &board));
    // 上端が行 19 だと、行 20 にもセルがある。
    let straddling = mino(MinoKind::T, 19, 3);
    assert!(!BevyGameOverService::check_lock_out(&straddling, &board));
    let visible = mino(MinoKind::T, 30, 3);
    assert!(!BevyGameOverService::check_lock_out(&visible, &board));
}
