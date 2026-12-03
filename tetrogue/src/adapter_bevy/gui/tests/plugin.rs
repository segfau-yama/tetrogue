//! GUI の Plugin。進行と入力は `core::Plugin` のテストで確かめる。ここでは、GUI が加えるものだけを確かめる。
use crate::adapter_bevy::core::models::mino::{Mino, MinoState};
use crate::adapter_bevy::gui;
use crate::adapter_bevy::gui::components::Smooth;
use crate::adapter_bevy::gui::systems::{Cell, Display, Field};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, gui::Plugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            16,
        )));
    app.update();
    app
}

/// すべての `Mino` の Entity が、種類の `Display`、`Smooth`、4マスの子を持つ。個数を返す。
fn assert_every_mino_is_displayed(app: &mut App) -> usize {
    let world = app.world_mut();
    let minos = world
        .query::<(&Mino, Option<&Display>, Option<&Smooth>, Option<&Children>)>()
        .iter(world)
        .map(|(mino, display, smooth, children)| {
            (
                mino.kind(),
                display.copied(),
                smooth.is_some(),
                children.map(|children| children.len()),
            )
        })
        .collect::<Vec<_>>();
    for (kind, display, smooth, children) in &minos {
        assert_eq!(*display, Some(Display::from(*kind)));
        assert!(*smooth);
        assert_eq!(*children, Some(4));
    }
    minos.len()
}

#[test]
fn camera_and_field_are_created_once_at_startup() {
    let mut app = app();
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    assert_eq!(world.query::<&Camera2d>().iter(world).count(), 1);
    assert_eq!(world.query::<&Field>().iter(world).count(), 1);
    assert_eq!(world.query::<&Cell>().iter(world).count(), 200);
}

#[test]
fn field_and_cells_persist_across_updates() {
    let mut app = app();
    let ids = |app: &mut App| {
        let world = app.world_mut();
        let mut ids = world
            .query_filtered::<Entity, Or<(With<Field>, With<Cell>)>>()
            .iter(world)
            .collect::<Vec<_>>();
        ids.sort();
        ids
    };
    let before = ids(&mut app);
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(ids(&mut app), before);
}

#[test]
fn every_mino_has_a_look_after_startup() {
    let mut app = app();
    // 起動で7個、最初の更新の補充で7個。
    assert_eq!(assert_every_mino_is_displayed(&mut app), 14);
}

#[test]
fn hud_is_created_at_startup() {
    let mut app = app();
    let world = app.world_mut();
    // 見出し 2、得点の見出しと数字、ゲームオーバー。
    assert_eq!(world.query::<&Text>().iter(world).count(), 5);
}

#[test]
fn minos_settle_on_their_targets() {
    let mut app = app();
    for _ in 0..10 {
        app.update();
    }
    let world = app.world_mut();
    let mut count = 0;
    for (smooth, transform) in world.query::<(&Smooth, &Transform)>().iter(world) {
        assert_eq!(transform.translation, smooth.target());
        count += 1;
    }
    assert_eq!(count, 14);
    // 操作中のミノは1つ。
    let moving = world
        .query::<&Mino>()
        .iter(world)
        .filter(|mino| matches!(mino.state(), MinoState::Move { .. }))
        .count();
    assert_eq!(moving, 1);
}

#[test]
fn minos_spawned_by_lock_and_refill_have_a_look() {
    let mut app = app();
    // ハードドロップで固定して、次のミノを出す。補充されたミノにも付く。
    for _ in 0..3 {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.clear();
        input.press(KeyCode::Space);
        app.update();
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.clear();
        input.release(KeyCode::Space);
        app.update();
    }
    assert!(assert_every_mino_is_displayed(&mut app) >= 7);
}
