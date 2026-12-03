use crate::fixtures::{battle_app, frame, run_of, state_of, tap, title_app};
use bevy::app::AppExit;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::title::component::{Choice, Menu};

fn selected(app: &mut App) -> Choice {
    let world = app.world_mut();
    world.query::<&Menu>().single(world).unwrap().selected()
}

fn exits(app: &App) -> usize {
    app.world()
        .resource::<Messages<AppExit>>()
        .iter_current_update_messages()
        .count()
}

#[test]
fn 起動するとタイトルで_ラン開始が選ばれている() {
    let mut app = title_app();
    assert_eq!(state_of(&app), AppState::Title);
    assert_eq!(selected(&mut app), Choice::Start);
}

#[test]
fn 上下のキーで項目を選ぶ() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(selected(&mut app), Choice::Quit);
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(selected(&mut app), Choice::Start);
    tap(&mut app, KeyCode::ArrowUp);
    assert_eq!(selected(&mut app), Choice::Quit);
    // 押し続けても、1回しか動かない。
    frame(&mut app, 16, &[KeyCode::ArrowDown], &[]);
    assert_eq!(selected(&mut app), Choice::Start);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(selected(&mut app), Choice::Start);
}

#[test]
fn ラン開始を決定すると_新しいランで戦闘が始まる() {
    let mut app = title_app();
    app.insert_resource(Run::default().won(900, 0).won(1, 0));
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(run_of(&app), Run::default());
}

#[test]
fn 終了を決定すると_アプリが終了する() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(exits(&app), 0);
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    assert_eq!(exits(&app), 1);
    assert_eq!(state_of(&app), AppState::Title);
}

#[test]
fn 終了キーで_アプリが終了する() {
    let mut app = title_app();
    frame(&mut app, 16, &[KeyCode::Escape], &[]);
    assert_eq!(exits(&app), 1);
}

#[test]
fn 戦闘中も_終了キーで終了できる() {
    let mut app = battle_app(1);
    frame(&mut app, 16, &[KeyCode::Escape], &[]);
    assert_eq!(exits(&app), 1);
}

#[test]
fn タイトルでは_メニューの操作が戦闘に効かない() {
    // タイトルでハードドロップのキーを押しても、盤面もミノもない。
    let mut app = title_app();
    frame(&mut app, 16, &[KeyCode::KeyW, KeyCode::Space], &[]);
    assert_eq!(state_of(&app), AppState::Title);
}
