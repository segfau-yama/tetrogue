use super::fixtures::{changes, press, setup, state, t_at};
use crate::adapter_bevy::core::models::board::Cell;
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

#[test]
fn hard_drop_locks_and_spawns_next() {
    for key in [KeyCode::KeyW, KeyCode::Space] {
        let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
        schedule.run(&mut world);
        press(&mut world, &[key]);
        schedule.run(&mut world);
        let (board, mino, next, _) = state(&mut world);
        // T が最下段に固定される。
        assert_eq!(board.0.cells[20][4], Cell::Mino(MinoKind::T));
        assert_eq!(board.0.cells[21][3..6], [Cell::Mino(MinoKind::T); 3],);
        assert_eq!(mino.0, Mino::new(MinoKind::I, Index { i: 1, j: 3 }));
        assert_eq!(next.0, Next(vec![MinoKind::O, MinoKind::T]));
        assert_eq!(changes(&world), [true, true, true, false]);
    }
}

#[test]
fn hard_drop_uses_mino_rotated_in_same_frame() {
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
    press(&mut world, &[KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, _, _, _) = state(&mut world);
    // 東向きの T は縦に3マス並ぶ。
    assert_eq!(board.0.cells[19][4], Cell::Mino(MinoKind::T));
    assert_eq!(board.0.cells[20][4], Cell::Mino(MinoKind::T));
    assert_eq!(board.0.cells[21][4], Cell::Mino(MinoKind::T));
}
