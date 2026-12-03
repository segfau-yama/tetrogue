use crate::fixtures::{
    BOTTOM, app, block, edited, empty_board, frame, grounded_t, put, remove_moving, set_board,
};
use bevy::prelude::*;
use tetrogue::game::board::component::Display;
use tetrogue::game::board::component::{Cell, DefeatedCover, EnemyPanel, Textures};
use tetrogue::game::core::models::mino::MinoKind;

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

#[test]
fn 固定したブロックの色がセルに反映される() {
    let mut app = app();
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    let world = app.world_mut();
    let colors = world
        .query::<(&Cell, &Sprite)>()
        .iter(world)
        .map(|(cell, sprite)| (cell.index(), sprite.color))
        .collect::<Vec<_>>();
    let color_at = |i: i32, j: i32| {
        colors
            .iter()
            .find(|(index, _)| index.i == i && index.j == j)
            .map(|(_, color)| *color)
    };
    assert_eq!(color_at(BOTTOM, 3), Some(Display::from(MinoKind::T).0));
    assert_eq!(color_at(BOTTOM, 0), Some(Color::NONE));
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
fn 敵の領域の枠が1つある() {
    let mut app = app();
    let world = app.world_mut();
    let visibility = world
        .query_filtered::<&Visibility, With<EnemyPanel>>()
        .single(world)
        .unwrap();
    assert_ne!(*visibility, Visibility::Hidden);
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
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(cover(&mut app), Visibility::Inherited);
}
