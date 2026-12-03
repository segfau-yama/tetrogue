//! CUI の Plugin。進行と入力は `core::Plugin` のテストで確かめる。ここでは、CUI が加えるものだけを確かめる。
use crate::adapter_bevy::core::models::mino::Mino;
use crate::adapter_bevy::cui_new;
use crate::adapter_bevy::cui_new::components::Display;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, cui_new::Plugin))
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
fn every_mino_has_display_after_startup() {
    let mut app = app();
    // 起動で7個、最初の更新の補充で7個。
    assert_eq!(assert_every_mino_is_displayed(&mut app), 14);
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
    // 固定したミノの Entity は消え、補充されて、次の1巡分が揃っている。
    assert!(assert_every_mino_is_displayed(&mut app) >= 7);
}
