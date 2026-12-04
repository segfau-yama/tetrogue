use crate::fixtures::{
    BOTTOM, app, battle_app_with_relics, block, edited, empty_board, frame, frame_held, grounded_t,
    put, remove_moving, set_board,
};
use bevy::prelude::*;
use num_complex::Complex;
use tetrogue::game::board::component::{Cell, DefeatedCover, Display, MinoColors, Textures};
use tetrogue::game::core::models::board::GARBAGE;
use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::shared::config::RelicKind;

#[test]
fn 見える行の_セルが盤面の大きさぶん作られる() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(world.query::<&Cell>().iter(world).count(), 200);
    // 隠し行(0〜19)のセルは作らない。
    assert!(
        world
            .query::<&Cell>()
            .iter(world)
            .all(|cell| cell.index().i >= 20)
    );
}

#[test]
fn セルとテクスチャは起動時に1回だけ作られる() {
    let mut app = app();
    (0..5).for_each(|_| frame(&mut app, 16, &[], &[]));
    let world = app.world_mut();
    assert_eq!(world.query::<&Cell>().iter(world).count(), 200);
    assert!(world.get_resource::<Textures>().is_some());
}

/// セルの `(行, 列)` ごとの色。
fn cell_colors(app: &mut App) -> Vec<((i32, i32), Color)> {
    let world = app.world_mut();
    world
        .query::<(&Cell, &Sprite)>()
        .iter(world)
        .map(|(cell, sprite)| ((cell.index().i, cell.index().j), sprite.color))
        .collect()
}

fn color_at(colors: &[((i32, i32), Color)], i: i32, j: i32) -> Option<Color> {
    colors
        .iter()
        .find(|(index, _)| *index == (i, j))
        .map(|(_, color)| *color)
}

#[test]
fn 固定したブロックは色なしでは同じ灰色() {
    let mut app = app();
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    let colors = cell_colors(&mut app);
    assert_eq!(
        color_at(&colors, BOTTOM, 3),
        Some(Display::of(MinoKind::T, &MinoColors::default()).color())
    );
    assert_eq!(
        color_at(&colors, BOTTOM, 3),
        Some(Display::of(MinoKind::I, &MinoColors::default()).color())
    );
    assert_eq!(color_at(&colors, BOTTOM, 0), Some(Color::NONE));
}

#[test]
fn 固定したブロックは色ありでは種類の色() {
    let mut app = battle_app_with_relics(&[(RelicKind::Color, 1)]);
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    let colors = cell_colors(&mut app);
    let t = Display::of(MinoKind::T, &MinoColors::new(true)).color();
    assert_eq!(color_at(&colors, BOTTOM, 3), Some(t));
    assert_ne!(t, Display::of(MinoKind::T, &MinoColors::default()).color());
}

#[test]
fn 色の選び方() {
    let off = MinoColors::default();
    let on = MinoColors::new(true);
    // 色なしは、どの種類も同じ。色ありは、種類ごとに違う。
    assert!(
        MinoKind::ALL
            .iter()
            .all(|&kind| Display::of(kind, &off) == Display::of(MinoKind::I, &off))
    );
    let colored = MinoKind::ALL
        .iter()
        .map(|&kind| format!("{:?}", Display::of(kind, &on).color()))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(colored.len(), MinoKind::ALL.len());
    // せり上がりのセルは、色の設定によらず灰色で、空きは透明。
    let garbage = Complex::new(GARBAGE, 0);
    assert_eq!(
        Display::of_cell(garbage, &off),
        Display::of_cell(garbage, &on)
    );
    assert_eq!(
        Display::of_cell(Complex::new(0, 0), &on).color(),
        Color::NONE
    );
    // 色ありのセルは、種類の色。
    assert_eq!(
        Display::of_cell(Complex::new(MinoKind::S.id(), 0), &on),
        Display::of(MinoKind::S, &on)
    );
}

#[test]
fn 盤面を空にするとセルの色も戻る() {
    let mut app = app();
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    set_board(&mut app, empty_board());
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    assert!(
        world
            .query::<(&Cell, &Sprite)>()
            .iter(world)
            .all(|(_, sprite)| sprite.color == Color::NONE)
    );
}

#[test]
fn 敗北の覆いは敗北したときだけ表示される() {
    let mut app = app();
    let cover = |app: &mut App| {
        let world = app.world_mut();
        *world
            .query_filtered::<&Visibility, With<DefeatedCover>>()
            .single(world)
            .unwrap()
    };
    assert_eq!(cover(&mut app), Visibility::Hidden);
    // 出現位置をブロックでふさいで、次のミノを出す(ブロックアウト)。
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if (19..=20).contains(&i) && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    remove_moving(&mut app);
    frame_held(&mut app, 16, &[], &[]);
    frame_held(&mut app, 16, &[], &[]);
    assert_eq!(cover(&mut app), Visibility::Inherited);
}
