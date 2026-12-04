use crate::fixtures::app;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};
use tetrogue::game::core::models::mino::Index;
use tetrogue::game::shared::component::BoardSize;
use tetrogue::game::shared::layout::*;

#[test]
fn 設計解像度は_16_9() {
    assert_eq!(DESIGN.x / DESIGN.y, 16.0 / 9.0);
}

#[test]
fn 盤面と_hold_next_の枠は左半分に収まる() {
    let board = BoardSize::new(10, 20, 20);
    let size = board_size(&board);
    assert_eq!(size, Vec2::new(10.0, 20.0) * CELL);
    // 盤面の左の枠(HOLD)は、盤面の幅 + 余白 + 枠の幅ぶん、左に広がる。
    let left = BOARD_CENTER.x - size.x / 2.0 - GAP - SIDE_PANEL;
    assert!(left >= -DESIGN.x / 2.0);
    let (center, panel) = right_panel(&board, 400.0);
    assert!(center.x + panel.x / 2.0 <= 0.0);
    assert!(center.x - panel.x / 2.0 >= BOARD_CENTER.x + size.x / 2.0);
    assert!(size.y <= DESIGN.y);
}

#[test]
fn 左の枠は被弾予定のゲージの左で_盤面の上端にそろい_画面に収まる() {
    let board = BoardSize::new(10, 20, 20);
    let size = board_size(&board);
    let (center, panel) = left_panel(&board, 132.0);
    assert_eq!(center.y + panel.y / 2.0, BOARD_CENTER.y + size.y / 2.0);
    assert!(center.x + panel.x / 2.0 <= BOARD_CENTER.x - size.x / 2.0 - GAUGE_SPACE);
    assert!(center.x - panel.x / 2.0 >= -DESIGN.x / 2.0);
}

#[test]
fn 右の枠は盤面の上端にそろう() {
    let board = BoardSize::new(10, 20, 20);
    let size = board_size(&board);
    let (center, panel) = right_panel(&board, 300.0);
    assert_eq!(center.y + panel.y / 2.0, BOARD_CENTER.y + size.y / 2.0);
}

#[test]
fn 敵の領域は右半分にある() {
    let (center, size) = ENEMY_PANEL;
    assert!(center.x - size.x / 2.0 >= 0.0);
    assert!(center.x + size.x / 2.0 <= DESIGN.x / 2.0);
    assert!(size.y <= DESIGN.y);
}

#[test]
fn セルの中心は盤面の位置から決まる() {
    let board = BoardSize::new(10, 20, 20);
    let size = board_size(&board);
    // 見える行の左上のマス。
    let top_left = cell_center(&board, Index { i: 20, j: 0 });
    assert_eq!(
        top_left,
        BOARD_CENTER + Vec2::new(-size.x / 2.0 + CELL / 2.0, size.y / 2.0 - CELL / 2.0)
    );
    // 隣のマスは、右に1マス、下に1マス。
    assert_eq!(
        cell_center(&board, Index { i: 21, j: 1 }) - top_left,
        Vec2::new(CELL, -CELL)
    );
    // 隠し行は、盤面の上にはみ出す。
    assert!(cell_center(&board, Index { i: 19, j: 0 }).y > BOARD_CENTER.y + size.y / 2.0);
}

#[test]
fn 盤面の幅と隠し行に合わせて配置が変わる() {
    let narrow = BoardSize::new(6, 10, 4);
    assert_eq!(board_size(&narrow), Vec2::new(6.0, 10.0) * CELL);
    let top_left = cell_center(&narrow, Index { i: 4, j: 0 });
    assert_eq!(
        top_left,
        BOARD_CENTER + Vec2::new(-3.0 * CELL + CELL / 2.0, 5.0 * CELL - CELL / 2.0)
    );
}

#[test]
fn 重なりの順は地_グリッド_固定ブロック_ゴースト_操作中の順() {
    const {
        assert!(Z_PANEL < Z_GRID);
        assert!(Z_GRID < Z_BLOCK);
        assert!(Z_BLOCK < Z_GHOST);
        assert!(Z_GHOST < Z_ACTIVE);
    }
}

#[test]
fn 外枠は4辺() {
    let bars = frame_bars(Vec2::new(100.0, 50.0));
    assert_eq!(bars.len(), 4);
    assert!(bars.iter().all(|(_, size)| size.x > 0.0 && size.y > 0.0));
}

#[test]
fn ui_node_は画面の中央を基準にした絶対位置() {
    let node = ui_node(Vec2::new(-100.0, 50.0), Vec2::new(40.0, 20.0));
    assert_eq!(node.position_type, PositionType::Absolute);
    assert_eq!(node.left, Val::Percent(50.0));
    assert_eq!(node.top, Val::Percent(50.0));
    assert_eq!(node.margin.left, Val::Px(-120.0));
    // UI は下が正なので、world の上(y が大きい方)は、上に寄る。
    assert_eq!(node.margin.top, Val::Px(-60.0));
    assert_eq!(node.width, Val::Px(40.0));
    assert_eq!(node.height, Val::Px(20.0));
}

#[test]
fn カメラは1つで_設計解像度が収まるように拡縮する() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(world.query::<&Camera2d>().iter(world).count(), 1);
    let projection = world.query::<&Projection>().single(world).unwrap();
    assert!(matches!(projection, Projection::Orthographic(_)));
}

#[test]
fn ui_scale_はウィンドウの狭い方に合わせる() {
    let mut app = app();
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(960, 1080),
            ..default()
        },
        PrimaryWindow,
    ));
    app.update();
    assert_eq!(app.world().resource::<UiScale>().0, 0.5);
}
