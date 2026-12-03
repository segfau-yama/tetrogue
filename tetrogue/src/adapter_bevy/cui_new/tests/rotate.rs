use super::fixtures::{
    BOTTOM, board, board_filled_except, changes, dcd_handling, facing, lock_down, lock_down_of,
    mino_after, next, next_frame, press, release, setup, shift, state, t_at, with_lock_down,
};
use crate::adapter_bevy::core::models::mino::{Direction, MinoKind};
use crate::adapter_bevy::core::models::mino::{LOCK_DOWN_COUNT, LOCK_DOWN_TIME};
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiHold, CuiMino, CuiNext, CuiShift};
use crate::adapter_bevy::cui_new::services::CuiServices;
use crate::adapter_bevy::cui_new::systems::*;
use crate::tetris_core::services::collision::CollisionService;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;

#[test]
fn rotations() {
    let rotated = |keys: &[KeyCode]| mino_after(t_at(5, 3), keys).direction();
    assert_eq!(rotated(&[KeyCode::KeyJ]), Direction::West);
    assert_eq!(rotated(&[KeyCode::KeyK]), Direction::East);
    assert_eq!(rotated(&[KeyCode::KeyL]), Direction::South);
}

#[test]
fn rotation_uses_wall_kick() {
    // 左端の縦向きの I は、そのままでは回転できないが、壁蹴りで置ける。
    let vertical = facing(MinoKind::I, 5, -2, Direction::East);
    let rotated = mino_after(vertical, &[KeyCode::KeyK]);
    assert_eq!(rotated.direction(), Direction::South);
    let board = CuiBoard(board());
    assert!(!CuiServices::check_collide(&CuiMino(rotated), &board));
}

#[test]
fn rotation_that_cannot_be_placed_keeps_mino() {
    let mino = t_at(5, 3);
    let (mut world, mut schedule) = setup(mino, vec![], false);
    world
        .query::<&mut CuiBoard>()
        .single_mut(&mut world)
        .unwrap()
        .0 = board_filled_except(mino);
    schedule.run(&mut world);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.0, mino);
    assert_eq!(changes(&world), [false; 4]);
}

#[test]
fn rotations_run_in_order() {
    // 時計回りのあとに反時計回りで、元の向きに戻る(直前の操作が回転だった記録は残る)。
    let mino = mino_after(t_at(5, 3), &[KeyCode::KeyK, KeyCode::KeyJ]);
    assert_eq!(lock_down_of(&mino).2, Some(Direction::West));
    assert_eq!(
        (mino.direction(), mino.index()),
        (Direction::North, t_at(5, 3).index())
    );
}

#[test]
fn rotation_does_not_cut_shift() {
    let (mut world, _) = setup(t_at(5, 3), vec![], false);
    let (handling, started) = dcd_handling();
    world.insert_resource(handling);
    *world
        .query::<&mut CuiShift>()
        .single_mut(&mut world)
        .unwrap() = started;
    press(&mut world, &[KeyCode::KeyK]);
    world.run_system_once(rotate_system).unwrap();
    assert_eq!(shift(&mut world), started);
}

#[test]
fn rotation_is_always_super_rotation() {
    // 左壁際の東向きの T。時計回りは、壁蹴りがなければ回れない。
    let at_wall = facing(MinoKind::T, 10, -1, Direction::East);
    let (mut world, mut schedule) = setup(at_wall, vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction(), Direction::South);
}

#[test]
fn rotate_system_rotates_each_entity_exactly_once() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    let second = world
        .spawn((
            CuiBoard(board()),
            CuiMino(t_at(5, 3)),
            CuiNext(next(&[MinoKind::I])),
            CuiHold::default(),
            CuiShift::default(),
        ))
        .id();
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    // どの Entity も、1回だけ回る。
    let directions = world
        .query::<&CuiMino>()
        .iter(&world)
        .map(|mino| mino.direction())
        .collect::<Vec<_>>();
    assert_eq!(directions, [Direction::East; 2]);
    assert_eq!(
        world.get::<CuiMino>(second).unwrap().direction(),
        Direction::East
    );
}

#[test]
fn rotate_onto_ground_does_not_reset_lock_down() {
    // 北向きの T は最下段の2行上で空中にあり、東向きに回ると接地する。
    let (mut world, mut schedule) = setup(t_at(BOTTOM - 2, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction(), Direction::East);
    // 空中からの回転では、やり直しを使わない。
    assert_eq!(lock_down(&mut world), (LOCK_DOWN_COUNT, LOCK_DOWN_TIME));
}

#[test]
fn rotate_on_ground_resets_lock_down() {
    // 接地中(最下段の1つ上の行に T)で、カウントダウンが進んだ状態から回転する。
    let grounded = with_lock_down(t_at(BOTTOM - 1, 3), 10, Duration::from_millis(200));
    let (mut world, mut schedule) = setup(grounded, vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    let mino = state(&mut world).1.0;
    assert_eq!(mino.direction(), Direction::East);
    // 回数が 1 減り、タイマーが 0.5 秒に戻る。
    assert_eq!(lock_down(&mut world), (9, LOCK_DOWN_TIME));
}

#[test]
fn rotate_in_air_does_not_change_lock_down() {
    let in_air = with_lock_down(t_at(5, 3), 10, Duration::from_millis(200));
    let (mut world, mut schedule) = setup(in_air, vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction(), Direction::East);
    assert_eq!(lock_down(&mut world), (10, Duration::from_millis(200)));
}

#[test]
fn rotation_that_cannot_be_placed_does_not_reset_lock_down() {
    let grounded = with_lock_down(t_at(BOTTOM - 1, 3), 10, Duration::from_millis(200));
    let (mut world, mut schedule) = setup(grounded, vec![], false);
    world
        .query::<&mut CuiBoard>()
        .single_mut(&mut world)
        .unwrap()
        .0 = board_filled_except(grounded);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.0, grounded);
    assert_eq!(lock_down(&mut world), (10, Duration::from_millis(200)));
}

#[test]
fn rotation_is_recorded_until_the_next_move() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    // 回転する前の向きが記録される。
    assert_eq!(
        lock_down_of(&state(&mut world).1.0).2,
        Some(Direction::North)
    );
    next_frame(&mut world);
    release(&mut world, &[KeyCode::KeyK]);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    // 移動すると、記録は解除される。
    assert_eq!(lock_down_of(&state(&mut world).1.0).2, None);
}
