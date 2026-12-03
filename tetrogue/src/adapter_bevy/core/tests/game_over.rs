use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::services::BevyGameOverService;
use crate::tetris_core::services::game_over::GameOverService;

#[test]
fn block_out_when_the_spawned_mino_overlaps_blocks() {
    let spawned = Mino::new(MinoKind::T, Index { i: 1, j: 3 });
    let empty = Board::new(10, 20, 2);
    assert!(!BevyGameOverService::check_block_out(&spawned, &empty));
    let cells = (0..22)
        .map(|i| {
            (0..10)
                .map(|j| {
                    if (i, j) == (2, 4) {
                        Complex::real(1)
                    } else {
                        Complex::ZERO
                    }
                })
                .collect()
        })
        .collect();
    let blocked = Board { cells, ..empty };
    assert!(BevyGameOverService::check_block_out(&spawned, &blocked));
}

#[test]
fn lock_out_when_every_cell_is_above_the_visible_area() {
    let board = Board::new(10, 20, 2);
    // 隠し行は 0 と 1。T の行列の上端が行 -1・0 のとき、セルは行 0 と 1 にある。
    let hidden = Mino::new(MinoKind::T, Index { i: 0, j: 3 });
    assert!(BevyGameOverService::check_lock_out(&hidden, &board));
    let straddling = Mino::new(MinoKind::T, Index { i: 1, j: 3 });
    assert!(!BevyGameOverService::check_lock_out(&straddling, &board));
    let visible = Mino::new(MinoKind::T, Index { i: 10, j: 3 });
    assert!(!BevyGameOverService::check_lock_out(&visible, &board));
}
