use crate::fixtures::{count, frame, go, state_of, tap, title_app};
use bevy::input::keyboard::KeyCode;
use tetrogue::game::shared::component::Player;
use tetrogue::game::shared::message::MenuChosen;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::MenuItem;
use tetrogue::game::shop::component::Leave as ShopLeave;

#[test]
fn もどるを決定すると_タイトルへ戻る() {
    let mut app = title_app();
    go(&mut app, AppState::Settings);
    assert_eq!(count::<Player>(&mut app), 0);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Title);
}

#[test]
fn ほかの項目の古い通知は_無視される() {
    let mut app = title_app();
    go(&mut app, AppState::Settings);
    // 印がない項目や、ショップ側の `Leave` の通知は無視する。
    let stale = app.world_mut().spawn_empty().id();
    let shop_leave = app.world_mut().spawn(ShopLeave).id();
    app.world_mut().write_message(MenuChosen(stale));
    app.world_mut().write_message(MenuChosen(shop_leave));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Settings);
    // 消えた項目の通知も、壊れない。
    let gone = app.world_mut().spawn(MenuItem).id();
    app.world_mut().despawn(gone);
    app.world_mut().write_message(MenuChosen(gone));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Settings);
}
