use super::fixtures::{
    board_filled_except, changes, dcd_handling, lock_down, mino_after, next, next_frame, press,
    release, set_lock_down, setup, shift, state, t_at,
};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiHold, CuiLockDown, CuiMino, CuiNext, CuiRotationRule, CuiShift,
};
use crate::adapter_bevy::cui_new::services::CuiServices;
use crate::adapter_bevy::cui_new::systems::*;
use crate::tetris_core::services::collision::CollisionService;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

#[test]
fn rotations() {
    let rotated = |keys: &[KeyCode]| mino_after(t_at(5, 3), keys).direction;
    assert_eq!(rotated(&[KeyCode::KeyJ]), Direction::West);
    assert_eq!(rotated(&[KeyCode::KeyK]), Direction::East);
    assert_eq!(rotated(&[KeyCode::KeyL]), Direction::South);
}

#[test]
fn rotation_uses_wall_kick() {
    // 左端の縦向きの I は、そのままでは回転できないが、壁蹴りで置ける。
    let vertical = Mino {
        direction: Direction::East,
        ..Mino::new(MinoKind::I, Index { i: 5, j: -2 })
    };
    let rotated = mino_after(vertical, &[KeyCode::KeyK]);
    assert_eq!(rotated.direction, Direction::South);
    let board = CuiBoard(Board::new(10, 20, 2));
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
    assert_eq!(mino.last_rotation, Some(Direction::West));
    assert_eq!(
        Mino {
            last_rotation: None,
            ..mino
        },
        t_at(5, 3)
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
    world
        .run_system_once(rotate_system::<BevySuperRotationService>)
        .unwrap();
    assert_eq!(shift(&mut world), started);
}

#[test]
fn rotation_rule_differs_per_entity_and_changes_at_runtime() {
    // 左壁際の東向きの T。時計回りは、壁蹴りがなければ回れない。
    let at_wall = Mino {
        direction: Direction::East,
        ..t_at(10, -1)
    };
    let (mut world, mut schedule) = setup(at_wall, vec![], false);
    let normal = world
        .spawn((
            CuiBoard(Board::new(10, 20, 2)),
            CuiMino(at_wall),
            CuiNext(next(&[MinoKind::I])),
            CuiHold::default(),
            CuiShift::default(),
            CuiLockDown::new(CuiMino(at_wall).lowest_row(), 15),
            CuiRotationRule::Normal,
        ))
        .id();
    let super_rule = world
        .query::<(Entity, &CuiRotationRule)>()
        .iter(&world)
        .find(|&(_, &rule)| rule == CuiRotationRule::Super)
        .unwrap()
        .0;
    let direction =
        |world: &World, entity: Entity| world.get::<CuiMino>(entity).unwrap().0.direction;
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(direction(&world, normal), Direction::East);
    assert_eq!(direction(&world, super_rule), Direction::South);
    // ルールを書き換えると、次の実行から反映される。
    *world.get_mut::<CuiRotationRule>(normal).unwrap() = CuiRotationRule::Super;
    release(&mut world, &[KeyCode::KeyK]);
    next_frame(&mut world);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(direction(&world, normal), Direction::South);
}

/// `rule` の Entity を、`setup` で作った World に加える。
fn spawn_with_rule(world: &mut World, mino: Mino, rule: CuiRotationRule) -> Entity {
    world
        .spawn((
            CuiBoard(Board::new(10, 20, 2)),
            CuiMino(mino),
            CuiNext(next(&[MinoKind::I])),
            CuiHold::default(),
            CuiShift::default(),
            CuiLockDown::new(CuiMino(mino).lowest_row(), 15),
            rule,
        ))
        .id()
}

fn direction(world: &World, entity: Entity) -> Direction {
    world.get::<CuiMino>(entity).unwrap().0.direction
}

/// 左壁際の東向きの T。時計回りは、壁蹴りがなければ回れない。
fn at_wall() -> Mino {
    Mino {
        direction: Direction::East,
        ..t_at(10, -1)
    }
}

#[test]
fn rotate_system_handles_only_its_own_rule() {
    let (mut world, _) = setup(at_wall(), vec![], false);
    let super_rule = world
        .query_filtered::<Entity, With<CuiRotationRule>>()
        .single(&world)
        .unwrap();
    let normal = spawn_with_rule(&mut world, at_wall(), CuiRotationRule::Normal);
    press(&mut world, &[KeyCode::KeyK]);
    // Normal の system は Super の Entity を回さない。
    world
        .run_system_once(rotate_system::<BevyNormalRotationService>)
        .unwrap();
    assert_eq!(direction(&world, normal), Direction::East);
    assert_eq!(direction(&world, super_rule), Direction::East);
    // Super の system は Normal の Entity を回さない。壁蹴りで回る。
    world
        .run_system_once(rotate_system::<BevySuperRotationService>)
        .unwrap();
    assert_eq!(direction(&world, normal), Direction::East);
    assert_eq!(direction(&world, super_rule), Direction::South);
}

#[test]
fn rotate_system_applies_rule_change_from_next_run() {
    let (mut world, _) = setup(at_wall(), vec![], false);
    let entity = spawn_with_rule(&mut world, at_wall(), CuiRotationRule::Normal);
    press(&mut world, &[KeyCode::KeyK]);
    let run_normal = |world: &mut World| {
        world
            .run_system_once(rotate_system::<BevyNormalRotationService>)
            .unwrap()
    };
    run_normal(&mut world);
    assert_eq!(direction(&world, entity), Direction::East);
    *world.get_mut::<CuiRotationRule>(entity).unwrap() = CuiRotationRule::Super;
    // 書き換えたあとは、Normal の system が処理しない。
    run_normal(&mut world);
    assert_eq!(direction(&world, entity), Direction::East);
    world
        .run_system_once(rotate_system::<BevySuperRotationService>)
        .unwrap();
    assert_eq!(direction(&world, entity), Direction::South);
}

#[test]
fn rotate_systems_rotate_each_entity_exactly_once() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    let normal = spawn_with_rule(&mut world, t_at(5, 3), CuiRotationRule::Normal);
    let super_rule = world
        .query::<(Entity, &CuiRotationRule)>()
        .iter(&world)
        .find(|&(_, &rule)| rule == CuiRotationRule::Super)
        .unwrap()
        .0;
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    // どのルールの Entity も、1回だけ回る(処理されない Entity も、2回回る Entity もない)。
    assert_eq!(direction(&world, normal), Direction::East);
    assert_eq!(direction(&world, super_rule), Direction::East);
}

#[test]
fn rotate_onto_ground_starts_lock_timer_without_using_a_reset() {
    // 北向きの T は最下段の2行上で空中にあり、東向きに回ると接地する。
    let (mut world, mut schedule) = setup(t_at(19, 3), vec![], false);
    let before = lock_down(&mut world);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction, Direction::East);
    assert_eq!(lock_down(&mut world), before.moved(true));
}

#[test]
fn rotate_on_ground_resets_lock_timer_and_uses_a_reset() {
    let (mut world, mut schedule) = setup(t_at(19, 3), vec![], false);
    let grounded = lock_down(&mut world).moved(true);
    set_lock_down(&mut world, grounded);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(lock_down(&mut world), grounded.moved(true));
}

#[test]
fn rotate_in_air_does_not_change_lock_down() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    let before = lock_down(&mut world);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction, Direction::East);
    assert_eq!(lock_down(&mut world), before);
}

#[test]
fn rotation_is_recorded_until_the_next_move() {
    let (mut world, mut schedule) = setup(t_at(5, 3), vec![], false);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    // 回転する前の向きが記録される。
    assert_eq!(state(&mut world).1.last_rotation, Some(Direction::North));
    next_frame(&mut world);
    release(&mut world, &[KeyCode::KeyK]);
    press(&mut world, &[KeyCode::KeyD]);
    schedule.run(&mut world);
    // 移動すると、記録は解除される。
    assert_eq!(state(&mut world).1.last_rotation, None);
}
