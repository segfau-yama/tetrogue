use super::fixtures::{changes, dcd_handling, press, setup, shift, state, t_at};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::cui_new::models::CuiShift;
use crate::adapter_bevy::cui_new::systems::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

#[test]
fn hold_ignores_other_operations() {
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, mino, next, hold) = state(&mut world);
    assert_eq!(mino.0, Mino::new(MinoKind::I, Index { i: 1, j: 3 }));
    assert_eq!(next.0, Next(vec![MinoKind::O, MinoKind::T]));
    assert_eq!(
        hold.0,
        Hold {
            kind: Some(MinoKind::T),
            used: true
        }
    );
    // ハードドロップは行われず、盤面は空のまま。
    assert_eq!(board.0, Board::new(10, 20, 2));
}

#[test]
fn used_hold_changes_nothing_and_skips_other_operations() {
    let used = Hold {
        kind: Some(MinoKind::O),
        used: true,
    };
    let (mut world, mut schedule) = setup(t_at(5, 3), used, false);
    schedule.run(&mut world);
    let before = state(&mut world);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world), before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn hold_and_hard_drop_cut_shift() {
    for key in [KeyCode::KeyH, KeyCode::KeyW] {
        let (mut world, _) = setup(t_at(5, 3), Hold::default(), false);
        let (handling, started) = dcd_handling();
        world.insert_resource(handling);
        *world
            .query::<&mut CuiShift>()
            .single_mut(&mut world)
            .unwrap() = started;
        press(&mut world, &[key]);
        if key == KeyCode::KeyH {
            world.run_system_once(hold_system).unwrap();
        } else {
            world.run_system_once(hard_drop_system).unwrap();
        }
        assert_ne!(shift(&mut world), started);
        assert_eq!(shift(&mut world), started.cut(&handling));
    }
}

#[test]
fn used_hold_does_not_cut_shift() {
    let used = Hold {
        kind: Some(MinoKind::O),
        used: true,
    };
    let (handling, started) = dcd_handling();
    for (hold, cut) in [(used, false), (Hold::default(), true)] {
        let (mut world, _) = setup(t_at(5, 3), hold, false);
        world.insert_resource(handling.clone());
        *world
            .query::<&mut CuiShift>()
            .single_mut(&mut world)
            .unwrap() = started;
        press(&mut world, &[KeyCode::KeyH]);
        world.run_system_once(hold_system).unwrap();
        // 使用済みのホールドでは変わらず、ホールドできるときは止まる。
        assert_eq!(shift(&mut world) != started, cut);
    }
}
