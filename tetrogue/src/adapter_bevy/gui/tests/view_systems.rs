//! 描画の system を、ウィンドウも GPU も使わずに、World と Schedule で動かす。
use super::fixtures::{board, config, t_at};
use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Index, MinoKind};
use crate::adapter_bevy::core::models::next::Next;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiGameOver, GuiHold, GuiMino, GuiNext};
use crate::adapter_bevy::gui::systems::{
    game_over_view_system, hold_view_system, locked_view_system, mino_view_system, next_view_system,
};
use crate::adapter_bevy::gui::view::{
    ActiveBlock, ActiveRoot, BlockImages, BoardRoot, GhostBlock, HoldBlock, LockedBlock, NextBlock,
    ShadeCover, cell_center, dimmed, layer, mino_color,
};
use bevy::prelude::*;
use std::collections::HashSet;

fn setup() -> (World, Schedule, Entity) {
    let mut world = World::new();
    world.insert_resource(config());
    world.init_resource::<BlockImages>();
    let root = world.spawn(BoardRoot).id();
    world.spawn((ActiveRoot, ChildOf(root)));
    let game = world
        .spawn((
            GuiBoard(board()),
            GuiMino(t_at(5, 3)),
            GuiNext(Next(vec![MinoKind::I, MinoKind::O, MinoKind::S])),
            GuiHold(Hold::default()),
        ))
        .id();
    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            locked_view_system,
            mino_view_system,
            hold_view_system,
            next_view_system,
            game_over_view_system,
        )
            .chain(),
    );
    schedule.run(&mut world);
    (world, schedule, game)
}

fn entities<T: Component>(world: &mut World) -> HashSet<Entity> {
    world
        .query_filtered::<Entity, With<T>>()
        .iter(world)
        .collect()
}

fn color_of(world: &World, entity: Entity) -> Color {
    world.get::<Sprite>(entity).unwrap().color
}

fn z_of(world: &World, entity: Entity) -> f32 {
    world.get::<Transform>(entity).unwrap().translation.z
}

#[test]
fn first_run_draws_ghost_active_and_next() {
    let (mut world, _, _) = setup();
    assert_eq!(entities::<LockedBlock>(&mut world).len(), 0);
    assert_eq!(entities::<GhostBlock>(&mut world).len(), 4);
    assert_eq!(entities::<ActiveBlock>(&mut world).len(), 4);
    assert_eq!(entities::<HoldBlock>(&mut world).len(), 0);
    // Next は3つだけなので、3つ分(4マスずつ)。
    assert_eq!(entities::<NextBlock>(&mut world).len(), 12);
    assert_eq!(entities::<ShadeCover>(&mut world).len(), 0);
}

#[test]
fn next_is_limited_to_next_visible_count() {
    let (mut world, mut schedule, game) = setup();
    world.get_mut::<GuiNext>(game).unwrap().0 = Next(MinoKind::ALL.to_vec());
    schedule.run(&mut world);
    assert_eq!(entities::<NextBlock>(&mut world).len(), 5 * 4);
}

#[test]
fn nothing_is_rebuilt_when_nothing_changed() {
    let (mut world, mut schedule, _) = setup();
    let before = (
        entities::<GhostBlock>(&mut world),
        entities::<ActiveBlock>(&mut world),
        entities::<NextBlock>(&mut world),
    );
    schedule.run(&mut world);
    let after = (
        entities::<GhostBlock>(&mut world),
        entities::<ActiveBlock>(&mut world),
        entities::<NextBlock>(&mut world),
    );
    assert_eq!(before, after);
}

#[test]
fn only_the_changed_part_is_rebuilt() {
    let (mut world, mut schedule, game) = setup();
    let next = entities::<NextBlock>(&mut world);
    let active = entities::<ActiveBlock>(&mut world);
    world.get_mut::<GuiMino>(game).unwrap().0 = t_at(6, 3);
    schedule.run(&mut world);
    assert_eq!(entities::<NextBlock>(&mut world), next);
    assert!(entities::<ActiveBlock>(&mut world).is_disjoint(&active));
    assert_eq!(entities::<ActiveBlock>(&mut world).len(), 4);
}

#[test]
fn active_mino_is_drawn_at_its_cells_in_its_color() {
    let (mut world, _, _) = setup();
    let mino = t_at(5, 3);
    let expected: HashSet<[i32; 2]> = mino
        .cells()
        .iter()
        .map(|&index| {
            let center = cell_center(&config(), index).unwrap();
            [center.x as i32, center.y as i32]
        })
        .collect();
    let active = entities::<ActiveBlock>(&mut world);
    let actual: HashSet<[i32; 2]> = active
        .iter()
        .map(|&entity| {
            let position = world.get::<Transform>(entity).unwrap().translation;
            [position.x as i32, position.y as i32]
        })
        .collect();
    assert_eq!(actual, expected);
    assert!(
        active
            .iter()
            .all(|&entity| color_of(&world, entity) == mino_color(MinoKind::T))
    );
}

#[test]
fn ghost_is_at_the_landing_position_below_the_active_mino() {
    let (mut world, _, _) = setup();
    let lowest = |world: &World, entities: &HashSet<Entity>| {
        entities
            .iter()
            .map(|&entity| world.get::<Transform>(entity).unwrap().translation.y)
            .fold(f32::MAX, f32::min)
    };
    let ghost = entities::<GhostBlock>(&mut world);
    let active = entities::<ActiveBlock>(&mut world);
    // T(5, 3) の最下段は行 6。空の盤面での着地は最下段の行 21 で、15 行下がる。
    let drop = lowest(&world, &active) - lowest(&world, &ghost);
    assert_eq!(drop, 15.0 * 80.0);
    assert!(
        ghost
            .iter()
            .all(|&entity| color_of(&world, entity).alpha() < 1.0)
    );
}

#[test]
fn ghost_stops_on_locked_blocks() {
    let (mut world, mut schedule, game) = setup();
    let filled = Board {
        cells: board()
            .cells
            .into_iter()
            .enumerate()
            .map(|(i, line)| {
                line.into_iter()
                    .map(|cell| {
                        if i == 21 {
                            Cell::Mino(MinoKind::Z)
                        } else {
                            cell
                        }
                    })
                    .collect()
            })
            .collect(),
        ..board()
    };
    world.get_mut::<GuiBoard>(game).unwrap().0 = filled;
    schedule.run(&mut world);
    let lowest_ghost = entities::<GhostBlock>(&mut world)
        .iter()
        .map(|&entity| world.get::<Transform>(entity).unwrap().translation.y)
        .fold(f32::MAX, f32::min);
    // 最下段が埋まっているので、T は行 20 までしか落ちない。
    let floor = cell_center(&config(), Index { i: 20, j: 3 }).unwrap().y;
    assert_eq!(lowest_ghost, floor);
    assert_eq!(entities::<LockedBlock>(&mut world).len(), 10);
}

#[test]
fn locked_blocks_use_the_kind_color_and_skip_hidden_rows() {
    let (mut world, mut schedule, game) = setup();
    // 隠し行の (0, 0) と、最下段の (21, 4) に置く。
    let cells = board()
        .cells
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            line.into_iter()
                .enumerate()
                .map(|(j, cell)| match (i, j) {
                    (0, 0) => Cell::Mino(MinoKind::I),
                    (21, 4) => Cell::Mino(MinoKind::L),
                    _ => cell,
                })
                .collect()
        })
        .collect();
    world.get_mut::<GuiBoard>(game).unwrap().0 = Board { cells, ..board() };
    schedule.run(&mut world);
    let locked = entities::<LockedBlock>(&mut world);
    assert_eq!(locked.len(), 1);
    let entity = *locked.iter().next().unwrap();
    assert_eq!(color_of(&world, entity), mino_color(MinoKind::L));
    assert_eq!(z_of(&world, entity), layer::LOCKED);
}

#[test]
fn z_order_is_locked_below_ghost_below_active() {
    let (mut world, _, _) = setup();
    let z = |world: &World, set: &HashSet<Entity>| z_of(world, *set.iter().next().unwrap());
    let ghost = entities::<GhostBlock>(&mut world);
    let active = entities::<ActiveBlock>(&mut world);
    assert!(layer::LOCKED < z(&world, &ghost));
    assert!(z(&world, &ghost) < z(&world, &active));
    assert!(z(&world, &active) < layer::SHADE);
}

#[test]
fn used_hold_is_dimmed() {
    let (mut world, mut schedule, game) = setup();
    world.get_mut::<GuiHold>(game).unwrap().0 = Hold {
        kind: Some(MinoKind::J),
        used: false,
    };
    schedule.run(&mut world);
    let hold = entities::<HoldBlock>(&mut world);
    assert_eq!(hold.len(), 4);
    assert!(
        hold.iter()
            .all(|&entity| color_of(&world, entity) == mino_color(MinoKind::J))
    );
    world.get_mut::<GuiHold>(game).unwrap().0.used = true;
    schedule.run(&mut world);
    let hold = entities::<HoldBlock>(&mut world);
    assert_eq!(hold.len(), 4);
    assert!(
        hold.iter()
            .all(|&entity| color_of(&world, entity) == dimmed(mino_color(MinoKind::J)))
    );
}

#[test]
fn emptied_hold_removes_its_blocks() {
    let (mut world, mut schedule, game) = setup();
    world.get_mut::<GuiHold>(game).unwrap().0.kind = Some(MinoKind::O);
    schedule.run(&mut world);
    world.get_mut::<GuiHold>(game).unwrap().0.kind = None;
    schedule.run(&mut world);
    assert_eq!(entities::<HoldBlock>(&mut world).len(), 0);
}

#[test]
fn game_over_adds_one_shade_above_everything() {
    let (mut world, mut schedule, game) = setup();
    world.entity_mut(game).insert(GuiGameOver);
    schedule.run(&mut world);
    schedule.run(&mut world);
    let shade = entities::<ShadeCover>(&mut world);
    assert_eq!(shade.len(), 1);
    assert_eq!(z_of(&world, *shade.iter().next().unwrap()), layer::SHADE);
}

#[test]
fn drawing_does_not_change_the_game_state() {
    let (mut world, mut schedule, game) = setup();
    let snapshot = |world: &World| {
        (
            world.get::<GuiBoard>(game).unwrap().clone(),
            *world.get::<GuiMino>(game).unwrap(),
            world.get::<GuiNext>(game).unwrap().clone(),
            *world.get::<GuiHold>(game).unwrap(),
        )
    };
    let before = snapshot(&world);
    world.entity_mut(game).insert(GuiGameOver);
    schedule.run(&mut world);
    assert_eq!(snapshot(&world), before);
    // 次の更新から見て、描画が書き戻して Changed にしていない。
    world.clear_trackers();
    schedule.run(&mut world);
    let changed = world
        .query_filtered::<Entity, Or<(
            Changed<GuiBoard>,
            Changed<GuiMino>,
            Changed<GuiNext>,
            Changed<GuiHold>,
        )>>()
        .iter(&world)
        .count();
    assert_eq!(changed, 0);
}
