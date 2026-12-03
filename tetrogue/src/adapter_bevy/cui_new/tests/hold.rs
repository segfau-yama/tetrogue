use super::fixtures::{changes, dcd_handling, held, next, press, setup, shift, spawned, state, t_at};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::adapter_bevy::cui_new::models::CuiShift;
use crate::adapter_bevy::cui_new::systems::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

#[test]
fn hold_ignores_other_operations() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, mino, queue, hold) = state(&mut world);
    // Next の先頭の I が出て、残りの O、T が詰まる。
    assert_eq!(mino.0, spawned(MinoKind::I));
    assert_eq!(queue.0, next(&[MinoKind::O, MinoKind::T]));
    // 操作中だった T は出現位置に戻って、使用済みのホールドになる。
    assert_eq!(hold.0, [held(MinoKind::T, true)]);
    // ハードドロップは行われず、盤面は空のまま。
    assert_eq!(board.0, Board::new(10, 20, 2));
}

#[test]
fn used_hold_changes_nothing_and_skips_other_operations() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![held(MinoKind::O, true)], false);
    schedule.run(&mut world);
    let before = state(&mut world);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world), before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn hold_swaps_with_unused_hold() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![held(MinoKind::O, false)], false);
    press(&mut world, &[KeyCode::KeyH]);
    schedule.run(&mut world);
    let (_, mino, queue, hold) = state(&mut world);
    // ホールドしていた O が出現位置に出て、Next は変わらない。
    assert_eq!(mino.0, spawned(MinoKind::O));
    assert_eq!(queue.0, next(&[MinoKind::I, MinoKind::O, MinoKind::T]));
    assert_eq!(hold.0, [held(MinoKind::T, true)]);
}

#[test]
fn hold_and_hard_drop_cut_shift() {
    for key in [KeyCode::KeyH, KeyCode::KeyW] {
        let (mut world, _) = setup(t_at(5, 3), vec![], false);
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
    let used = vec![held(MinoKind::O, true)];
    let (handling, started) = dcd_handling();
    for (hold, cut) in [(used, false), (vec![], true)] {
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
