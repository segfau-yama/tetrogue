use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::services::BevySpinService;
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::spin::SpinService;

const E: Complex = Complex::ZERO;
const X: Complex = Complex::real(6);

/// `open` のマス以外をすべて固定済みにした盤面。
fn filled_except(open: &[Index]) -> Board {
    let cells = (0..8)
        .map(|i| {
            (0..8)
                .map(|j| if open.contains(&Index { i, j }) { E } else { X })
                .collect()
        })
        .collect();
    Board {
        cells,
        ..Board::new(8, 8, 0)
    }
}

fn mino(kind: MinoKind) -> Mino {
    Mino::new(kind, Index { i: 3, j: 3 })
}

#[test]
fn a_boxed_in_rotated_mino_is_a_spin() {
    for kind in MinoKind::ALL {
        let rotated = <Mino as MinoModel>::rotate_cw(mino(kind));
        let board = filled_except(&rotated.cells());
        assert!(BevySpinService::check_spin(&rotated, &board), "{kind:?}");
    }
}

#[test]
fn without_a_rotation_it_is_not_a_spin() {
    let boxed = mino(MinoKind::T);
    let board = filled_except(&boxed.cells());
    assert!(!BevySpinService::check_spin(&boxed, &board));
}

#[test]
fn a_move_after_the_rotation_clears_the_spin() {
    let rotated = <Mino as MinoModel>::rotate_cw(mino(MinoKind::T));
    let moved = <Mino as MinoModel>::right_shift(rotated);
    let board = filled_except(&moved.cells());
    assert!(!BevySpinService::check_spin(&moved, &board));
}

#[test]
fn a_rotated_mino_that_can_move_in_any_direction_is_not_a_spin() {
    let rotated = <Mino as MinoModel>::rotate_cw(mino(MinoKind::T));
    let cells = rotated.cells();
    let shifted = |di: i32, dj: i32| -> Vec<Index> {
        cells
            .iter()
            .map(|cell| Index {
                i: cell.i + di,
                j: cell.j + dj,
            })
            .collect()
    };
    // 上・下・左・右のどれか1方向だけ空いている。
    for (name, di, dj) in [
        ("up", -1, 0),
        ("down", 1, 0),
        ("left", 0, -1),
        ("right", 0, 1),
    ] {
        let open = [cells.clone(), shifted(di, dj)].concat();
        let board = filled_except(&open);
        assert!(!BevySpinService::check_spin(&rotated, &board), "{name}");
    }
}

#[test]
fn walls_and_floor_count_as_blocked() {
    let rotated = Mino {
        direction: Direction::East,
        last_rotation: Some(Direction::North),
        ..Mino::new(MinoKind::O, Index { i: 6, j: 6 })
    };
    // 盤面 8x8 の右下の角に O を置くと、右・下は壁、上と左は空きなので、スピンではない。
    assert!(!BevySpinService::check_spin(&rotated, &Board::new(8, 8, 0)));
}
