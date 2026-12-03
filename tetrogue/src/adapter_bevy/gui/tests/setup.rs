use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::gui::components::{Cell, Field, Ghost, Stats, Textures};
use crate::adapter_bevy::gui::style::*;
use crate::adapter_bevy::gui::systems::{
    background_setup_system, field_setup_system, ghost_setup_system, panel_setup_system,
    stats_setup_system, textures_setup_system,
};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(BoardConfig::load());
    world.init_resource::<Textures>();
    world
}

fn sprites_with(world: &mut World, size: Vec2) -> Vec<Vec3> {
    world
        .query::<(&Sprite, &Transform)>()
        .iter(world)
        .filter(|(sprite, _)| sprite.custom_size == Some(size))
        .map(|(_, transform)| transform.translation)
        .collect()
}

#[test]
fn textures_are_default_without_an_asset_server() {
    let mut world = World::new();
    world.run_system_once(textures_setup_system).unwrap();
    assert_eq!(world.resource::<Textures>().block(), &Handle::default());
}

#[test]
fn background_covers_more_than_the_design_size() {
    let mut world = world();
    world.run_system_once(background_setup_system).unwrap();
    let design = design_size(&BoardConfig::load());
    assert!(BACKGROUND_SIZE.x > design.x && BACKGROUND_SIZE.y > design.y);
    assert_eq!(
        sprites_with(&mut world, BACKGROUND_SIZE),
        [Vec3::new(0.0, 0.0, Z_BACKGROUND)]
    );
}

#[test]
fn field_has_grid_lines_a_frame_and_cells_in_the_right_order() {
    let config = BoardConfig::load();
    let mut world = world();
    world.run_system_once(field_setup_system).unwrap();
    let board = board_size(&config);
    // 縦線は幅 - 1 本、横線は見える行数 - 1 本。
    assert_eq!(
        sprites_with(&mut world, Vec2::new(GRID_THICKNESS, board.y)).len(),
        config.width - 1
    );
    assert_eq!(
        sprites_with(&mut world, Vec2::new(board.x, GRID_THICKNESS)).len(),
        config.visible_rows - 1
    );
    // 外枠は4辺。盤面の外側にある。
    let t = FRAME_THICKNESS;
    let bars = world
        .query::<(&Sprite, &Transform)>()
        .iter(&world)
        .filter(|(sprite, _)| sprite.color == FRAME_COLOR)
        .map(|(_, transform)| transform.translation.truncate())
        .collect::<Vec<_>>();
    assert_eq!(bars.len(), 4);
    assert!(bars.contains(&Vec2::new(0.0, (board.y + t) / 2.0)));
    assert!(bars.contains(&Vec2::new((board.x + t) / 2.0, 0.0)));
    assert_eq!(world.query::<&Cell>().iter(&world).count(), 200);
    assert_eq!(world.query::<&Field>().iter(&world).count(), 1);
    // 重なり: 背景 < 地 < グリッド < 固定ブロック < ゴースト < 残像 < 操作中 < 演出。
    assert!(
        [
            Z_BACKGROUND,
            Z_PANEL,
            Z_GRID,
            Z_BLOCK,
            Z_GHOST,
            Z_TRAIL,
            Z_ACTIVE,
            Z_EFFECT
        ]
        .windows(2)
        .all(|pair| pair[0] < pair[1])
    );
}

#[test]
fn panels_have_a_frame_each() {
    let config = BoardConfig::load();
    let mut world = world();
    world.run_system_once(panel_setup_system).unwrap();
    let panels = world
        .query::<(&Sprite, &Children)>()
        .iter(&world)
        .map(|(sprite, children)| (sprite.custom_size.unwrap(), children.len()))
        .collect::<Vec<_>>();
    assert_eq!(
        panels,
        [(hold_panel(&config).1, 4), (next_panel(&config).1, 4)]
    );
}

#[test]
fn stats_and_ghost_are_created_once() {
    let mut world = world();
    world.run_system_once(stats_setup_system).unwrap();
    world.run_system_once(ghost_setup_system).unwrap();
    assert_eq!(world.query::<&Stats>().iter(&world).count(), 1);
    assert_eq!(world.query::<&Ghost>().iter(&world).count(), 1);
}
