use crate::fixtures::{filled_except, mino};
use classic::core::models::board::Board;
use classic::core::models::mino::{Index, Mino, MinoKind, MinoState};
use classic::core::services::BevySpinService;
use tetris_core::models::mino::MinoModel;
use tetris_core::services::spin::SpinService;

fn at(kind: MinoKind) -> Mino {
    mino(kind, 3, 3)
}

#[test]
fn a_boxed_in_rotated_mino_is_a_spin() {
    for kind in MinoKind::ALL {
        let rotated = <Mino as MinoModel>::rotate_cw(at(kind));
        let board = filled_except(8, 8, &rotated.cells());
        assert_eq!(
            BevySpinService::check_spin(&rotated, &board),
            Some(rotated),
            "{kind:?}"
        );
    }
}

#[test]
fn without_a_rotation_it_is_not_a_spin() {
    let boxed = at(MinoKind::T);
    let board = filled_except(8, 8, &boxed.cells());
    assert_eq!(BevySpinService::check_spin(&boxed, &board), None);
}

#[test]
fn a_move_after_the_rotation_clears_the_spin() {
    let rotated = <Mino as MinoModel>::rotate_cw(at(MinoKind::T));
    let moved = <Mino as MinoModel>::right_shift(rotated);
    let board = filled_except(8, 8, &moved.cells());
    assert_eq!(BevySpinService::check_spin(&moved, &board), None);
}

#[test]
fn a_rotated_mino_that_can_move_in_any_direction_is_not_a_spin() {
    let rotated = <Mino as MinoModel>::rotate_cw(at(MinoKind::T));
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
        let board = filled_except(8, 8, &open);
        assert_eq!(
            BevySpinService::check_spin(&rotated, &board),
            None,
            "{name}"
        );
    }
}

#[test]
fn walls_and_floor_count_as_blocked() {
    let rotated = <Mino as MinoModel>::rotate_cw(mino(MinoKind::O, 6, 6));
    // 盤面 8x8 の右下の角に O を置くと、右・下は壁、上と左は空きなので、スピンではない。
    assert_eq!(
        BevySpinService::check_spin(&rotated, &Board::new(8, 8, 0)),
        None
    );
}

#[test]
fn only_a_moving_mino_can_spin() {
    let rotated = <Mino as MinoModel>::rotate_cw(at(MinoKind::T));
    let board = filled_except(8, 8, &rotated.cells());
    let held = Mino::new(
        rotated.kind(),
        rotated.index(),
        rotated.direction(),
        MinoState::Hold { locked: false },
    );
    assert_eq!(BevySpinService::check_spin(&held, &board), None);
}
