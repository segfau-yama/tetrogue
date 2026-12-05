use crate::fixtures::{
    battle_app, count, frame, go, leave_shop, run_of, set_run, state_of, tap, title_app,
};
use bevy::app::AppExit;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::component::Player;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::Menu;

fn selected(app: &mut App) -> usize {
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
    assert_eq!(selected(&mut app), 0);
}

#[test]
fn 上下のキーで項目を選ぶ() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(selected(&mut app), 1);
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(selected(&mut app), 2);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowDown);
    // 最後の項目の下は、最後の項目のまま。
    assert_eq!(selected(&mut app), 3);
    tap(&mut app, KeyCode::ArrowUp);
    assert_eq!(selected(&mut app), 2);
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::ArrowUp);
    assert_eq!(selected(&mut app), 0);
    // 押し続けても、1回しか動かない。
    frame(&mut app, 16, &[KeyCode::ArrowDown], &[]);
    assert_eq!(selected(&mut app), 1);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(selected(&mut app), 1);
    // 左右は、前後の項目へ動く(先頭の前は末尾)。
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(selected(&mut app), 2);
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(selected(&mut app), 3);
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(selected(&mut app), 0);
    tap(&mut app, KeyCode::ArrowLeft);
    assert_eq!(selected(&mut app), 3);
}

#[test]
fn ラン開始を決定すると_新しいランで戦闘が始まる() {
    let mut app = title_app();
    // 前のランの `Run` が残っていても、新しいランは `Run::default()` から始まる。
    go(&mut app, AppState::Battle);
    set_run(&mut app, Run::default().won(900, 0).won(1, 0));
    go(&mut app, AppState::Title);
    assert_eq!(count::<Player>(&mut app), 0);
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(run_of(&mut app), Run::default());
}

#[test]
fn 終了を決定すると_アプリが終了する() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(exits(&app), 0);
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    assert_eq!(exits(&app), 1);
    assert_eq!(state_of(&app), AppState::Title);
}

#[test]
fn ショップを決定すると_ショップへ進み_もどるでタイトルへ戻る() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Shop);
    // ラン中ではないので、`Player` はない。
    assert_eq!(count::<Player>(&mut app), 0);
    leave_shop(&mut app);
    assert_eq!(state_of(&app), AppState::Title);
    assert_eq!(exits(&app), 0);
}

#[test]
fn 設定を決定すると_設定画面へ進み_もどるでタイトルへ戻る() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Settings);
    // ラン中ではないので、`Player` はない。
    assert_eq!(count::<Player>(&mut app), 0);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Title);
    assert_eq!(exits(&app), 0);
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

#[test]
fn 決定キーで_選んでいる項目が通知される() {
    use tetrogue::game::shared::message::MenuChosen;
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowDown);
    let quit = {
        let world = app.world_mut();
        let (menu, children) = world.query::<(&Menu, &Children)>().single(world).unwrap();
        menu.chosen(children).unwrap()
    };
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    let chosen: Vec<_> = app
        .world()
        .resource::<Messages<MenuChosen>>()
        .iter_current_update_messages()
        .copied()
        .collect();
    assert_eq!(chosen, vec![MenuChosen(quit)]);
}
