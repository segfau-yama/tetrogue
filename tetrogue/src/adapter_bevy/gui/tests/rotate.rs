use super::fixtures::{
    board_filled_except, changes, dcd_handling, lock_down, mino_after, next_frame, press, release,
    set_lock_down, setup, shift, state, t_at,
};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use crate::adapter_bevy::gui::models::{
    GuiBoard, GuiHold, GuiLockDown, GuiMino, GuiNext, GuiRotationRule, GuiShift,
};
use crate::adapter_bevy::gui::services::GuiServices;
use crate::adapter_bevy::gui::systems::*;
use crate::tetris_core::services::placement::PlacementService;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;

#[test]
fn rotations() {
    let rotated = |keys: &[KeyCode]| mino_after(t_at(5, 3), keys).direction;
    assert_eq!(rotated(&[KeyCode::KeyJ]), Direction::West);
    assert_eq!(rotated(&[KeyCode::KeyK]), Direction::East);
    assert_eq!(rotated(&[KeyCode::KeyH]), Direction::South);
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
    let board = GuiBoard(Board::new(10, 20, 2));
    assert!(GuiServices::is_valid(&board, &GuiMino(rotated)));
}

#[test]
fn rotation_that_cannot_be_placed_keeps_mino() {
    let mino = t_at(5, 3);
    let (mut world, mut schedule) = setup(mino, Hold::default(), false);
    world
        .query::<&mut GuiBoard>()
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
    // 反時計回りのあとに時計回りで、元の向きに戻る。
    assert_eq!(
        mino_after(t_at(5, 3), &[KeyCode::KeyK, KeyCode::KeyJ]),
        t_at(5, 3)
    );
}

#[test]
fn rotation_does_not_cut_shift() {
    let (mut world, _) = setup(t_at(5, 3), Hold::default(), false);
    let (handling, started) = dcd_handling();
    world.insert_resource(handling);
    *world
        .query::<&mut GuiShift>()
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
    let (mut world, mut schedule) = setup(at_wall, Hold::default(), false);
    let normal = world
        .spawn((
            GuiBoard(Board::new(10, 20, 2)),
            GuiMino(at_wall),
            GuiNext(Next(vec![MinoKind::I])),
            GuiHold(Hold::default()),
            GuiShift::default(),
            GuiLockDown::new(GuiMino(at_wall).lowest_row(), 15),
            GuiRotationRule::Normal,
        ))
        .id();
    let super_rule = world
        .query::<(Entity, &GuiRotationRule)>()
        .iter(&world)
        .find(|&(_, &rule)| rule == GuiRotationRule::Super)
        .unwrap()
        .0;
    let direction =
        |world: &World, entity: Entity| world.get::<GuiMino>(entity).unwrap().0.direction;
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(direction(&world, normal), Direction::East);
    assert_eq!(direction(&world, super_rule), Direction::South);
    // ルールを書き換えると、次の実行から反映される。
    *world.get_mut::<GuiRotationRule>(normal).unwrap() = GuiRotationRule::Super;
    release(&mut world, &[KeyCode::KeyK]);
    next_frame(&mut world);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(direction(&world, normal), Direction::South);
}

/// `rule` の Entity を、`setup` で作った World に加える。
fn spawn_with_rule(world: &mut World, mino: Mino, rule: GuiRotationRule) -> Entity {
    world
        .spawn((
            GuiBoard(Board::new(10, 20, 2)),
            GuiMino(mino),
            GuiNext(Next(vec![MinoKind::I])),
            GuiHold(Hold::default()),
            GuiShift::default(),
            GuiLockDown::new(GuiMino(mino).lowest_row(), 15),
            rule,
        ))
        .id()
}

fn direction(world: &World, entity: Entity) -> Direction {
    world.get::<GuiMino>(entity).unwrap().0.direction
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
    let (mut world, _) = setup(at_wall(), Hold::default(), false);
    let super_rule = world
        .query_filtered::<Entity, With<GuiRotationRule>>()
        .single(&world)
        .unwrap();
    let normal = spawn_with_rule(&mut world, at_wall(), GuiRotationRule::Normal);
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
    let (mut world, _) = setup(at_wall(), Hold::default(), false);
    let entity = spawn_with_rule(&mut world, at_wall(), GuiRotationRule::Normal);
    press(&mut world, &[KeyCode::KeyK]);
    let run_normal = |world: &mut World| {
        world
            .run_system_once(rotate_system::<BevyNormalRotationService>)
            .unwrap()
    };
    run_normal(&mut world);
    assert_eq!(direction(&world, entity), Direction::East);
    *world.get_mut::<GuiRotationRule>(entity).unwrap() = GuiRotationRule::Super;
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
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
    let normal = spawn_with_rule(&mut world, t_at(5, 3), GuiRotationRule::Normal);
    let super_rule = world
        .query::<(Entity, &GuiRotationRule)>()
        .iter(&world)
        .find_map(|(entity, rule)| (*rule == GuiRotationRule::Super).then_some(entity))
        .unwrap();
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    // どのルールの Entity も、1回だけ回る(処理されない Entity も、2回回る Entity もない)。
    assert_eq!(direction(&world, normal), Direction::East);
    assert_eq!(direction(&world, super_rule), Direction::East);
}

#[test]
fn rotate_onto_ground_starts_lock_timer_without_using_a_reset() {
    // 北向きの T は最下段の2行上で空中にあり、東向きに回ると接地する。
    let (mut world, mut schedule) = setup(t_at(19, 3), Hold::default(), false);
    let before = lock_down(&mut world);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction, Direction::East);
    assert_eq!(lock_down(&mut world), before.moved(true));
}

#[test]
fn rotate_on_ground_resets_lock_timer_and_uses_a_reset() {
    let (mut world, mut schedule) = setup(t_at(19, 3), Hold::default(), false);
    let grounded = lock_down(&mut world).moved(true);
    set_lock_down(&mut world, grounded);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(lock_down(&mut world), grounded.moved(true));
}

#[test]
fn rotate_in_air_does_not_change_lock_down() {
    let (mut world, mut schedule) = setup(t_at(5, 3), Hold::default(), false);
    let before = lock_down(&mut world);
    press(&mut world, &[KeyCode::KeyK]);
    schedule.run(&mut world);
    assert_eq!(state(&mut world).1.direction, Direction::East);
    assert_eq!(lock_down(&mut world), before);
}
