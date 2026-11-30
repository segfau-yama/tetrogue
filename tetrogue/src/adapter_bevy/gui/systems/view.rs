use crate::adapter_bevy::core::models::board::Cell;
use crate::adapter_bevy::core::models::mino::Index;
use crate::adapter_bevy::gui::config::BoardConfig;
use crate::adapter_bevy::gui::effects::FrameMaterial;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiGameOver, GuiHold, GuiMino, GuiNext};
use crate::adapter_bevy::gui::services::GuiServices;
use crate::adapter_bevy::gui::view::{
    ActiveBlock, ActiveRoot, BACKGROUND_ASPECT, BACKGROUND_BRIGHTNESS, BACKGROUND_HEIGHT,
    BlockImages, BoardRoot, CELL, FRAME_RADIUS, GHOST_ALPHA, GRID_ALPHA, GhostBlock, HOLD_HEIGHT,
    HoldBlock, LockedBlock, MINI_CELL, NextBlock, PANEL, ShadeCover, cell_center, dimmed,
    hold_center, hold_mino_center, layer, mini_offsets, mino_color, next_center, next_panel_center,
    next_panel_height, panel_color, view_size,
};
use crate::tetris_core::services::placement::PlacementService;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::sprite_render::MeshMaterial2d;

/// グリッドの線の太さ。
const GRID_THICKNESS: f32 = 2.0;

/// 色だけの四角形。中心 `center`、奥行き `z`。
pub(super) fn rect(color: Color, size: Vec2, center: Vec2, z: f32) -> (Sprite, Transform) {
    (
        Sprite::from_color(color, size),
        Transform::from_translation(center.extend(z)),
    )
}

/// 1マス分のブロック。`image` に `color` を掛ける。`cell` はマスの大きさ。
fn block(
    image: &Handle<Image>,
    color: Color,
    center: Vec2,
    cell: f32,
    z: f32,
) -> (Sprite, Transform) {
    (
        Sprite {
            image: image.clone(),
            color,
            custom_size: Some(Vec2::splat(cell)),
            ..default()
        },
        Transform::from_translation(center.extend(z)),
    )
}

/// 起動時に、カメラと、変わらない見た目(背景の写真、枠、グリッド)を作る。
pub fn setup_view_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    config: Res<BoardConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut frames: ResMut<Assets<FrameMaterial>>,
) {
    let size = view_size(&config);
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: size.x,
                min_height: size.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));

    commands.spawn((
        Sprite {
            image: asset_server.load("gui/background.png"),
            color: Color::srgb(
                BACKGROUND_BRIGHTNESS,
                BACKGROUND_BRIGHTNESS,
                BACKGROUND_BRIGHTNESS,
            ),
            custom_size: Some(Vec2::new(
                BACKGROUND_HEIGHT * BACKGROUND_ASPECT,
                BACKGROUND_HEIGHT,
            )),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, layer::BACKGROUND),
    ));

    // 盤面、HOLD、NEXT を、黒い塗りと細い線の枠で作る。枠は内側の矩形の外に付く。
    // 盤面の枠とグリッドとブロックは、同じ `BoardRoot` の子にして、揺れるときに一緒に動かす。
    let root = commands.spawn(BoardRoot).id();
    commands.spawn((ActiveRoot, ChildOf(root)));
    let board = Vec2::new(config.width as f32, config.visible_rows as f32) * CELL;
    let frame_specs = [
        (Vec2::ZERO, board, Some(root)),
        (hold_center(&config), Vec2::new(PANEL, HOLD_HEIGHT), None),
        (
            next_panel_center(&config),
            Vec2::new(PANEL, next_panel_height(&config)),
            None,
        ),
    ];
    for (center, inner, parent) in frame_specs {
        let material = FrameMaterial::new(inner, FRAME_RADIUS, panel_color());
        let mut frame = commands.spawn((
            Mesh2d(meshes.add(Rectangle::from_size(material.quad_size()))),
            MeshMaterial2d(frames.add(material)),
            Transform::from_translation(center.extend(layer::FRAME)),
        ));
        if let Some(parent) = parent {
            frame.insert(ChildOf(parent));
        }
    }

    let line = Color::srgba(1.0, 1.0, 1.0, GRID_ALPHA);
    (1..config.width).for_each(|j| {
        let x = j as f32 * CELL - board.x / 2.0;
        commands.spawn((
            rect(
                line,
                Vec2::new(GRID_THICKNESS, board.y),
                Vec2::new(x, 0.0),
                layer::GRID,
            ),
            ChildOf(root),
        ));
    });
    (1..config.visible_rows).for_each(|i| {
        let y = i as f32 * CELL - board.y / 2.0;
        commands.spawn((
            rect(
                line,
                Vec2::new(board.x, GRID_THICKNESS),
                Vec2::new(0.0, y),
                layer::GRID,
            ),
            ChildOf(root),
        ));
    });
}

/// 固定済みのブロックを、盤面が変わったときだけ作り直す。隠し行は描かない。
pub fn locked_view_system(
    mut commands: Commands,
    config: Res<BoardConfig>,
    old: Query<Entity, With<LockedBlock>>,
    images: Res<BlockImages>,
    root: Single<Entity, With<BoardRoot>>,
    board: Single<&GuiBoard, Changed<GuiBoard>>,
) {
    old.iter()
        .for_each(|entity| commands.entity(entity).despawn());
    for (i, line) in board.cells.iter().enumerate() {
        for (j, cell) in line.iter().enumerate() {
            let index = Index {
                i: i as i32,
                j: j as i32,
            };
            if let (Cell::Mino(kind), Some(center)) = (cell, cell_center(&config, index)) {
                commands.spawn((
                    LockedBlock,
                    block(
                        &images.block,
                        mino_color(*kind),
                        center,
                        CELL,
                        layer::LOCKED,
                    ),
                    ChildOf(*root),
                ));
            }
        }
    }
}

/// ゴーストと操作中のミノを、盤面かミノが変わったときだけ作り直す。操作中のミノの滑りは `slide_view_system`。
/// ゴーストは `hard_drop` で求めた着地位置で、盤面もミノも変えない。
pub fn mino_view_system(
    mut commands: Commands,
    config: Res<BoardConfig>,
    old: Query<Entity, Or<(With<GhostBlock>, With<ActiveBlock>)>>,
    images: Res<BlockImages>,
    root: Single<Entity, With<BoardRoot>>,
    active_root: Single<Entity, With<ActiveRoot>>,
    game: Single<(&GuiBoard, &GuiMino), Or<(Changed<GuiBoard>, Changed<GuiMino>)>>,
) {
    old.iter()
        .for_each(|entity| commands.entity(entity).despawn());
    let (board, mino) = *game;
    let color = mino_color(mino.kind).with_alpha(GHOST_ALPHA);
    let ghost = GuiServices::hard_drop(board, *mino);
    for index in ghost.cells() {
        if let Some(center) = cell_center(&config, index) {
            commands.spawn((
                GhostBlock,
                block(&images.block, color, center, CELL, layer::GHOST),
                ChildOf(*root),
            ));
        }
    }
    for index in mino.cells() {
        if let Some(center) = cell_center(&config, index) {
            commands.spawn((
                ActiveBlock,
                block(
                    &images.block,
                    mino_color(mino.kind),
                    center,
                    CELL,
                    layer::ACTIVE,
                ),
                ChildOf(*active_root),
            ));
        }
    }
}

/// HOLD 枠のミノを、ホールドが変わったときだけ作り直す。使用済みなら暗くする。
pub fn hold_view_system(
    mut commands: Commands,
    config: Res<BoardConfig>,
    old: Query<Entity, With<HoldBlock>>,
    images: Res<BlockImages>,
    hold: Single<&GuiHold, Changed<GuiHold>>,
) {
    old.iter()
        .for_each(|entity| commands.entity(entity).despawn());
    if let Some(kind) = hold.0.kind {
        let color = if hold.0.used {
            dimmed(mino_color(kind))
        } else {
            mino_color(kind)
        };
        for offset in mini_offsets(kind) {
            let center = hold_mino_center(&config) + offset * MINI_CELL;
            commands.spawn((
                HoldBlock,
                block(&images.block, color, center, MINI_CELL, layer::LOCKED),
            ));
        }
    }
}

/// NEXT 枠のミノを、`next_visible_count` 個だけ縦に並べる。Next が変わったときだけ作り直す。
pub fn next_view_system(
    mut commands: Commands,
    config: Res<BoardConfig>,
    old: Query<Entity, With<NextBlock>>,
    images: Res<BlockImages>,
    next: Single<&GuiNext, Changed<GuiNext>>,
) {
    old.iter()
        .for_each(|entity| commands.entity(entity).despawn());
    for (slot, kind) in next.0.0.iter().take(config.next_visible_count).enumerate() {
        for offset in mini_offsets(*kind) {
            let center = next_center(&config, slot) + offset * MINI_CELL;
            commands.spawn((
                NextBlock,
                block(
                    &images.block,
                    mino_color(*kind),
                    center,
                    MINI_CELL,
                    layer::LOCKED,
                ),
            ));
        }
    }
}

/// ゲームオーバーになった更新で、盤面を暗くする覆いを1枚だけ作る。
pub fn game_over_view_system(
    mut commands: Commands,
    config: Res<BoardConfig>,
    root: Single<Entity, With<BoardRoot>>,
    _game_over: Single<Entity, Added<GuiGameOver>>,
) {
    let size = Vec2::new(config.width as f32, config.visible_rows as f32) * CELL;
    commands.spawn((
        ShadeCover,
        rect(
            Color::srgba(0.0, 0.0, 0.0, 0.6),
            size,
            Vec2::ZERO,
            layer::SHADE,
        ),
        ChildOf(*root),
    ));
}
