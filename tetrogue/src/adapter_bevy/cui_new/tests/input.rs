use super::fixtures::{
    BOTTOM, changes, lock_down, mino_after, next_frame, press, release, run, setup, shift, state,
    t_at, with_block, with_lock_down,
};
use crate::adapter_bevy::core::models::mino::{
    Index, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind,
};
use crate::adapter_bevy::cui_new::config::{ControlConfig, HandlingConfig};
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiShift, CuiSoftDrop};
use crate::adapter_bevy::cui_new::systems::*;
use bevy::app::AppExit;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;

#[test]
fn shift_moves_one_cell_on_press() {
    assert_eq!(mino_after(t_at(5, 3), &[KeyCode::KeyA]), t_at(5, 2));
    assert_eq!(mino_after(t_at(5, 3), &[KeyCode::KeyD]), t_at(5, 4));
}

#[test]
fn shift_waits_for_das_then_moves_at_arr() {
    let (mut world, mut schedule) = setup(t_at(5, 4), vec![], false);
    press(&mut world, &[KeyCode::KeyA]);
    run(&mut world, &mut schedule, 0);
    assert_eq!(state(&mut world).1.0, t_at(5, 3));
    next_frame(&mut world);
    // DAS(150ms)の前は動かない。
    run(&mut world, &mut schedule, 149);
    assert_eq!(state(&mut world).1.0, t_at(5, 3));
    run(&mut world, &mut schedule, 1);
    assert_eq!(state(&mut world).1.0, t_at(5, 2));
    // ARR(30ms)の間隔で動く。
    run(&mut world, &mut schedule, 29);
    assert_eq!(state(&mut world).1.0, t_at(5, 2));
    run(&mut world, &mut schedule, 1);
    assert_eq!(state(&mut world).1.0, t_at(5, 1));
}

#[test]
fn shift_stops_when_key_released() {
    let (mut world, mut schedule) = setup(t_at(5, 4), vec![], false);
    press(&mut world, &[KeyCode::KeyD]);
    run(&mut world, &mut schedule, 0);
    next_frame(&mut world);
    release(&mut world, &[KeyCode::KeyD]);
    run(&mut world, &mut schedule, 1000);
    assert_eq!(state(&mut world).1.0, t_at(5, 5));
}

#[test]
fn shift_with_zero_arr_goes_to_wall() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    world.insert_resource(HandlingConfig {
        arr_ms: 0,
        ..HandlingConfig::load()
    });
    press(&mut world, &[KeyCode::KeyD]);
    run(&mut world, &mut schedule, 0);
    next_frame(&mut world);
    run(&mut world, &mut schedule, 150);
    // T は幅3なので、右端は j = 7。
    assert_eq!(state(&mut world).1.0, t_at(5, 7));
}

#[test]
fn shift_stops_at_wall() {
    let (mut world, mut schedule) = setup(t_at(5, 1), vec![], false);
    press(&mut world, &[KeyCode::KeyA]);
    run(&mut world, &mut schedule, 0);
    next_frame(&mut world);
    run(&mut world, &mut schedule, 1000);
    assert_eq!(state(&mut world).1.0, t_at(5, 0));
}

#[test]
fn shift_state_only_when_hold_pressed() {
    let (mut world, _) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyH, KeyCode::KeyA]);
    world.run_system_once(shift_system).unwrap();
    assert_eq!(state(&mut world).1.0, t_at(5, 3));
    // 状態は更新されている。
    assert_ne!(shift(&mut world), CuiShift::default());
}

#[test]
fn soft_drop_key_does_not_move_mino() {
    assert_eq!(mino_after(t_at(5, 3), &[KeyCode::KeyS]), t_at(5, 3));
}

#[test]
fn game_over_entity_cannot_be_operated() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], true);
    schedule.run(&mut world);
    let before = state(&mut world);
    let shift_before = shift(&mut world);
    press(
        &mut world,
        &[KeyCode::KeyA, KeyCode::KeyK, KeyCode::KeyH, KeyCode::KeyW],
    );
    run(&mut world, &mut schedule, 1000);
    assert_eq!(state(&mut world), before);
    assert_eq!(shift(&mut world), shift_before);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn no_input_or_unchanged_result_does_not_change_components() {
    let (mut world, mut schedule) = setup(t_at(5, 0), vec![], false);
    schedule.run(&mut world);
    // 初期化直後は、すべて Changed になっている。
    assert_eq!(changes(&world), [true; 4]);
    schedule.run(&mut world);
    assert_eq!(changes(&world), [false; 4]);
    // 左端で左を押しても、ミノは変わらない。
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    assert_eq!(changes(&world), [false; 4]);
    next_frame(&mut world);
    release(&mut world, &[KeyCode::KeyA]);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    // 動かしたときは、ミノだけが Changed になる。
    assert_eq!(changes(&world), [false, true, false, false]);
}

#[test]
fn quit_sends_app_exit() {
    let sent = |keys: &[KeyCode]| {
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(ControlConfig::load());
        world.init_resource::<Messages<AppExit>>();
        press(&mut world, keys);
        world.run_system_once(quit_input_system).unwrap();
        world
            .resource_mut::<Messages<AppExit>>()
            .drain()
            .collect::<Vec<_>>()
    };
    assert_eq!(sent(&[KeyCode::Escape]), [AppExit::Success]);
    assert_eq!(sent(&[KeyCode::KeyA]), []);
}

#[derive(Resource, Default)]
struct SoftDropChanged(bool);

fn record_soft_drop_change(
    mut changed: ResMut<SoftDropChanged>,
    query: Query<(), Changed<CuiSoftDrop>>,
) {
    changed.0 = !query.is_empty();
}

fn soft_drop_of(world: &mut World) -> CuiSoftDrop {
    *world.query::<&CuiSoftDrop>().single(world).unwrap()
}

#[test]
fn soft_drop_system_follows_key() {
    let (mut world, _) = setup(t_at(5, 3), vec![], false);
    assert_eq!(soft_drop_of(&mut world), CuiSoftDrop(false));
    press(&mut world, &[KeyCode::KeyS]);
    world.run_system_once(soft_drop_system).unwrap();
    assert_eq!(soft_drop_of(&mut world), CuiSoftDrop(true));
    // 押し続けている間は、押した瞬間でなくても真のまま。
    next_frame(&mut world);
    world.run_system_once(soft_drop_system).unwrap();
    assert_eq!(soft_drop_of(&mut world), CuiSoftDrop(true));
    release(&mut world, &[KeyCode::KeyS]);
    world.run_system_once(soft_drop_system).unwrap();
    assert_eq!(soft_drop_of(&mut world), CuiSoftDrop(false));
}

#[test]
fn soft_drop_system_does_not_change_when_unchanged() {
    let (mut world, _) = setup(t_at(5, 3), vec![], false);
    world.init_resource::<SoftDropChanged>();
    let mut schedule = Schedule::default();
    schedule.add_systems((soft_drop_system, record_soft_drop_change).chain());
    // 追加した直後の実行は、Changed になる。
    schedule.run(&mut world);
    schedule.run(&mut world);
    assert!(!world.resource::<SoftDropChanged>().0);
    press(&mut world, &[KeyCode::KeyS]);
    schedule.run(&mut world);
    assert!(world.resource::<SoftDropChanged>().0);
    // 押し続けても変わらない。
    next_frame(&mut world);
    schedule.run(&mut world);
    assert!(!world.resource::<SoftDropChanged>().0);
}

/// 接地中で、カウントダウンが進んだ状態の、最下段の1つ上の行の T。
fn grounded_t(i: i32, j: i32) -> Mino {
    with_lock_down(t_at(i, j), 10, Duration::from_millis(200))
}

#[test]
fn shift_on_ground_resets_lock_down() {
    let (mut world, mut schedule) = setup(grounded_t(BOTTOM - 1, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.index(), t_at(BOTTOM - 1, 4).index());
    // タイマーが戻り、回数が 1 減る。
    assert_eq!(lock_down(&mut world), (9, LOCK_DOWN_TIME));
}

#[test]
fn shift_leaving_ground_resets_lock_down() {
    // 最下段の左端の1マスだけを埋める。T は、その上で接地している。
    let (mut world, mut schedule) = setup(grounded_t(BOTTOM - 2, 0), vec![], false);
    let board = world.query::<&CuiBoard>().single(&world).unwrap().0.clone();
    world
        .query::<&mut CuiBoard>()
        .single_mut(&mut world)
        .unwrap()
        .0 = with_block(&board, Index { i: BOTTOM, j: 0 }, MinoKind::Z);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    // 右に動くと、下が空いて接地しなくなる。接地中の移動だったので、やり直しを1回使う。
    assert_eq!(state(&mut world).1.index(), t_at(BOTTOM - 2, 1).index());
    assert_eq!(lock_down(&mut world), (9, LOCK_DOWN_TIME));
}

#[test]
fn shift_in_air_does_not_change_lock_down() {
    let in_air = with_lock_down(t_at(5, 3), 10, Duration::from_millis(200));
    let (mut world, mut schedule) = setup(in_air, vec![], false);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.index(), t_at(5, 4).index());
    assert_eq!(lock_down(&mut world), (10, Duration::from_millis(200)));
}

#[test]
fn shift_onto_ground_does_not_reset_lock_down() {
    // 左端の1マスだけ段になっている。空中の T が右から、段の上に動いて接地する。
    let (mut world, mut schedule) = setup(t_at(BOTTOM - 2, 4), vec![], false);
    let board = world.query::<&CuiBoard>().single(&world).unwrap().0.clone();
    world
        .query::<&mut CuiBoard>()
        .single_mut(&mut world)
        .unwrap()
        .0 = with_block(&board, Index { i: BOTTOM, j: 2 }, MinoKind::Z);
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.index(), t_at(BOTTOM - 2, 3).index());
    // 動く前は空中だったので、やり直しを使わない。
    assert_eq!(lock_down(&mut world), (LOCK_DOWN_COUNT, LOCK_DOWN_TIME));
}

#[test]
fn shift_blocked_does_not_change_lock_down() {
    let (mut world, mut schedule) = setup(grounded_t(BOTTOM - 1, 0), vec![], false);
    press(&mut world, &[KeyCode::KeyA]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.index(), t_at(BOTTOM - 1, 0).index());
    assert_eq!(lock_down(&mut world), (10, Duration::from_millis(200)));
}
