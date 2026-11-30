//! 見た目の調整値と、GPU なしで確かめられる部分(マテリアルの値、起動時に作る Entity)。
use super::fixtures::config;
use crate::adapter_bevy::gui::effects::FrameMaterial;
use crate::adapter_bevy::gui::systems::setup_view_system;
use crate::adapter_bevy::gui::view::{
    BACKGROUND_ASPECT, BACKGROUND_HEIGHT, FRAME_BORDER, FRAME_RADIUS, HOLD_HEIGHT, PANEL,
    frame_color, frame_quad_size, hold_center, layer, next_center, panel_color, view_size,
};
use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::sprite_render::MeshMaterial2d;

#[test]
fn frame_quad_is_larger_than_the_inner_rectangle_on_every_side() {
    let inner = Vec2::new(400.0, 300.0);
    let size = frame_quad_size(inner);
    assert!(size.x > inner.x + 2.0 * FRAME_BORDER);
    assert!(size.y > inner.y + 2.0 * FRAME_BORDER);
}

#[test]
fn frames_stay_inside_the_view() {
    let config = config();
    let half = view_size(&config) / 2.0;
    let margin = FRAME_BORDER + 2.0;
    let board_half = Vec2::new(5.0, 10.0) * 80.0;
    assert!(hold_center(&config).x - PANEL / 2.0 - margin >= -half.x);
    assert!(next_center(&config, 0).x + PANEL / 2.0 + margin <= half.x);
    assert!(board_half.x + margin < half.x);
    assert!(board_half.y + margin <= half.y);
}

#[test]
fn hold_panel_is_top_aligned_with_the_board() {
    let config = config();
    let hold_top = hold_center(&config).y + HOLD_HEIGHT / 2.0;
    assert_eq!(hold_top, 10.0 * 80.0);
}

#[test]
fn frame_material_keeps_geometry_and_uses_the_style_values() {
    let inner = Vec2::new(400.0, 600.0);
    let frame = FrameMaterial::new(inner, FRAME_RADIUS, panel_color());
    assert_eq!(frame.params.inner_half_size, inner / 2.0);
    assert_eq!(frame.quad_size(), frame_quad_size(inner));
    assert_eq!(frame.params.radius, FRAME_RADIUS);
    assert_eq!(frame.params.border, FRAME_BORDER);
    assert_eq!(frame.params.color, frame_color().into());
    // 塗りはほぼ不透明で、写真が透けすぎない。
    assert!(frame.params.fill.alpha > 0.85);
}

fn setup_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<FrameMaterial>()
        .insert_resource(config())
        .add_systems(Startup, setup_view_system);
    app.update();
    app
}

#[test]
fn background_photo_covers_a_view_larger_than_the_minimum() {
    let mut app = setup_app();
    let config = config();
    let world = app.world_mut();
    let (sprite, transform) = world
        .query::<(&Sprite, &Transform)>()
        .iter(world)
        .find(|(sprite, _)| {
            sprite
                .custom_size
                .is_some_and(|size| size.y == BACKGROUND_HEIGHT)
        })
        .unwrap();
    let size = sprite.custom_size.unwrap();
    assert_eq!(size.x, BACKGROUND_HEIGHT * BACKGROUND_ASPECT);
    assert_eq!(transform.translation.z, layer::BACKGROUND);
    // 最小の表示範囲を、縦長にも横長にも覆える。
    let view = view_size(&config);
    assert!(size.x >= view.x * 2.0 && size.y >= view.y * 1.4);
}

#[test]
fn startup_spawns_three_frames_between_background_and_grid() {
    let mut app = setup_app();
    let world = app.world_mut();
    let frames = world
        .query::<(&MeshMaterial2d<FrameMaterial>, &Transform)>()
        .iter(world)
        .map(|(_, transform)| transform.translation.z)
        .collect::<Vec<_>>();
    assert_eq!(frames, [layer::FRAME; 3]);
    assert!(layer::BACKGROUND < layer::FRAME && layer::FRAME < layer::GRID);
}
