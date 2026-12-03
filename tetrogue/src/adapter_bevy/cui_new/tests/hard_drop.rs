use super::fixtures::{cell_at, changes, next, press, setup, spawned, state, t_at};
use crate::adapter_bevy::core::models::board::Cell;
use crate::adapter_bevy::core::models::complex::Complex;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiGameOver, CuiScoreBoard};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

#[test]
fn hard_drop_locks_and_spawns_next() {
    for key in [KeyCode::KeyW, KeyCode::Space] {
        let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
        schedule.run(&mut world);
        press(&mut world, &[key]);
        schedule.run(&mut world);
        let (board, mino, next, _) = state(&mut world);
        // T が最下段に固定される。
        assert_eq!(cell_at(&board, 20, 4), Cell::Mino(MinoKind::T));
        assert_eq!(
            [3, 4, 5].map(|j| cell_at(&board, 21, j)),
            [Cell::Mino(MinoKind::T); 3]
        );
        assert_eq!(mino.0, spawned(MinoKind::I));
        // 残りの O、T の後ろに、1巡分が補充されている。
        assert_eq!(next.0[..2], self::next(&[MinoKind::O, MinoKind::T]));
        assert_eq!(next.0.len(), 2 + MinoKind::ALL.len());
        assert_eq!(changes(&world), [true, true, true, false]);
    }
}

#[test]
fn hard_drop_uses_mino_rotated_in_same_frame() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, _, _, _) = state(&mut world);
    // 東向きの T は縦に3マス並ぶ。
    assert_eq!(cell_at(&board, 19, 4), Cell::Mino(MinoKind::T));
    assert_eq!(cell_at(&board, 20, 4), Cell::Mino(MinoKind::T));
    assert_eq!(cell_at(&board, 21, 4), Cell::Mino(MinoKind::T));
}

#[test]
fn hard_drop_scores_two_points_per_cell() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    schedule.run(&mut world);
    press(&mut world, &[KeyCode::KeyW]);
    schedule.run(&mut world);
    // 北向きの T は、行 5 から 15 マス落ちて行 20 に着地する。
    let score_board = *world.query::<&CuiScoreBoard>().single(&world).unwrap();
    assert_eq!(score_board.score, 2 * 15);
}

#[test]
fn hard_drop_locking_above_visible_rows_is_game_over() {
    let game_overs = |world: &mut World| world.query::<&CuiGameOver>().iter(world).count();
    // 隠し行(上から2行)に収まる位置までしか落ちない盤面。3行目は、左端だけ空けて埋める。
    let (mut world, mut schedule) = setup(
        Mino::new(MinoKind::O, Index { i: 0, j: 3 }),
        vec![],
        false,
    );
    world
        .query::<&mut CuiBoard>()
        .single_mut(&mut world)
        .unwrap()
        .0
        .cells[2] = (0..10)
        .map(|j| {
            if j == 0 {
                Complex::ZERO
            } else {
                Complex::from(Cell::Mino(MinoKind::Z))
            }
        })
        .collect();
    press(&mut world, &[KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(game_overs(&mut world), 1);
    // ふつうのハードドロップでは、ゲームオーバーにならない。
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(game_overs(&mut world), 0);
}
