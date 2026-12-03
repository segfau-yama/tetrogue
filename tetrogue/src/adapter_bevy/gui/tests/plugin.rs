//! GUI の Plugin。進行と入力は `core::Plugin` のテストで確かめる。ここでは、GUI が加えるものだけを確かめる。
use crate::adapter_bevy::core::config::BoardConfig;
use crate::adapter_bevy::core::models::mino::{Mino, MinoState};
use crate::adapter_bevy::gui;
use crate::adapter_bevy::gui::systems::Display;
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

/// すべての `Mino` の Entity が、その種類の `Display` を持つ。
fn assert_every_mino_is_displayed(app: &mut App) -> usize {
    let world = app.world_mut();
    let minos = world
        .query::<(&Mino, Option<&Display>)>()
        .iter(world)
        .map(|(mino, display)| (mino.kind(), display.copied()))
        .collect::<Vec<_>>();
    for (kind, display) in &minos {
        assert_eq!(*display, Some(Display::from(*kind)));
    }
    minos.len()
}

#[test]
fn camera_is_created_once_at_startup() {
    let mut app = app();
    app.update();
    let world = app.world_mut();
    assert_eq!(world.query::<&Camera2d>().iter(world).count(), 1);
}

#[test]
fn every_mino_has_display_after_startup() {
    let mut app = app();
    // 起動で7個、最初の更新の補充で7個。
    assert_eq!(assert_every_mino_is_displayed(&mut app), 14);
}

#[test]
fn board_is_drawn_after_startup() {
    let mut app = app();
    let world = app.world_mut();
    // 出現したばかりの操作中のミノは、一部が隠し行にある。見えるマスだけ描く。
    let hidden = BoardConfig::load().hidden_rows as i32;
    let visible = world
        .query::<&Mino>()
        .iter(world)
        .filter(|mino| matches!(mino.state(), MinoState::Move { .. }))
        .flat_map(|mino| mino.cells())
        .filter(|index| index.i >= hidden)
        .count();
    // 盤面・HOLD・NEXT の板 3、操作中のミノの見えるマス、Next 5 個分の 20(Hold は空)。
    assert_eq!(
        world.query::<&Sprite>().iter(world).count(),
        3 + visible + 20
    );
}

#[test]
fn minos_spawned_by_lock_and_refill_have_display() {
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
