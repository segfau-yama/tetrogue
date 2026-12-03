use super::fixtures::{QUEUE, changes, next, press, setup, state, t_at};
use crate::adapter_bevy::core::models::board::Cell;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use bevy::input::keyboard::KeyCode;

#[test]
fn hard_drop_locks_and_spawns_next() {
    for key in [KeyCode::KeyW, KeyCode::Space] {
        let (mut world, mut schedule) = setup(t_at(5, 3), None, false);
        schedule.run(&mut world);
        press(&mut world, &[key]);
        schedule.run(&mut world);
        let (board, mino, queue, _) = state(&mut world);
        // T が最下段に固定される。
        assert_eq!(board.0.cell(Index { i: 20, j: 4 }), Cell::Mino(MinoKind::T));
        for j in 3..6 {
            assert_eq!(board.0.cell(Index { i: 21, j }), Cell::Mino(MinoKind::T));
        }
        assert_eq!(mino.0, Mino::new(MinoKind::I, Index { i: 1, j: 3 }));
        assert_eq!(queue.0, next(&QUEUE[1..]));
        assert_eq!(changes(&world), [true, true, true, false]);
    }
}

#[test]
fn hard_drop_uses_mino_rotated_in_same_frame() {
    let (mut world, mut schedule) = setup(t_at(5, 3), None, false);
    press(&mut world, &[KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, _, _, _) = state(&mut world);
    // 東向きの T は縦に3マス並ぶ。
    for i in 19..=21 {
        assert_eq!(board.0.cell(Index { i, j: 4 }), Cell::Mino(MinoKind::T));
    }
}
