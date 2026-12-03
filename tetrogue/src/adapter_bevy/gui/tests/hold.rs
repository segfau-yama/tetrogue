use super::fixtures::{QUEUE, changes, dcd_handling, held, next, press, setup, shift, state, t_at};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoKind};
use crate::adapter_bevy::gui::models::GuiShift;
use crate::adapter_bevy::gui::systems::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyCode;

#[test]
fn hold_ignores_other_operations() {
    let (mut world, mut schedule) = setup(t_at(5, 3), None, false);
    press(&mut world, &[KeyCode::KeyL, KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    let (board, mino, queue, hold) = state(&mut world);
    assert_eq!(mino.0, Mino::new(MinoKind::I, Index { i: 1, j: 3 }));
    assert_eq!(queue.0, next(&QUEUE[1..]));
    // 入れたミノは出現位置に戻り、固定するまでホールドできない。
    assert_eq!(hold.0, held(MinoKind::T, true));
    // ハードドロップは行われず、盤面は空のまま。
    assert_eq!(board.0, Board::new(10, 20, 2));
}

#[test]
fn locked_hold_changes_nothing_and_skips_other_operations() {
    let (mut world, mut schedule) = setup(t_at(5, 3), held(MinoKind::O, true), false);
    schedule.run(&mut world);
    let before = state(&mut world);
    press(&mut world, &[KeyCode::KeyL, KeyCode::KeyK, KeyCode::KeyW]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world), before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn hold_and_hard_drop_cut_shift() {
    for key in [KeyCode::KeyL, KeyCode::KeyW] {
        let (mut world, _) = setup(t_at(5, 3), None, false);
        let (handling, started) = dcd_handling();
        world.insert_resource(handling);
        *world
            .query::<&mut GuiShift>()
            .single_mut(&mut world)
            .unwrap() = started;
        press(&mut world, &[key]);
        if key == KeyCode::KeyL {
            world.run_system_once(hold_system).unwrap();
        } else {
            world.run_system_once(hard_drop_system).unwrap();
        }
        assert_ne!(shift(&mut world), started);
        assert_eq!(shift(&mut world), started.cut(&handling));
    }
}

#[test]
fn locked_hold_does_not_cut_shift() {
    let (handling, started) = dcd_handling();
    for (hold, cut) in [(held(MinoKind::O, true), false), (None, true)] {
        let (mut world, _) = setup(t_at(5, 3), hold, false);
        world.insert_resource(handling.clone());
        *world
            .query::<&mut GuiShift>()
            .single_mut(&mut world)
            .unwrap() = started;
        press(&mut world, &[KeyCode::KeyL]);
        world.run_system_once(hold_system).unwrap();
        // ホールドできないときは変わらず、ホールドできるときは止まる。
        assert_eq!(shift(&mut world) != started, cut);
    }
}
