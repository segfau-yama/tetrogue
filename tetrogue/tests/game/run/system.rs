use crate::fixtures::{battle_app, count, frame, go, run_of, set_run, state_of, tap};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::board::component::DefeatCause;
use tetrogue::game::run::component::{Run, ToShop};
use tetrogue::game::shared::message::MenuChosen;
use tetrogue::game::shared::schedule::AppState;

fn run_end_app() -> bevy::app::App {
    let mut app = battle_app(1);
    set_run(
        &mut app,
        Run::default().won(100, 0).lost(20, DefeatCause::TopOut),
    );
    go(&mut app, AppState::RunEnd);
    app
}

#[test]
fn ラン終了画面で決定キーを押すと_ショップへ進む() {
    let mut app = run_end_app();
    assert_eq!(state_of(&app), AppState::RunEnd);
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Shop);
}

#[test]
fn ラン終了画面は_ほかのキーでは戻らない() {
    let mut app = run_end_app();
    // 戦闘の操作のキー(ハードドロップなど)を連打していても、飛ばさない。
    frame(
        &mut app,
        16,
        &[KeyCode::KeyW, KeyCode::Space, KeyCode::KeyA],
        &[],
    );
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::RunEnd);
}

#[test]
fn ランの記録は_ラン終了画面の間は残り_ショップへ進むと消える() {
    let mut app = run_end_app();
    frame(&mut app, 16, &[], &[]);
    assert_eq!(run_of(&mut app).total_score(), 120);
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Shop);
    assert_eq!(count::<Run>(&mut app), 0);
}

#[test]
fn ラン終了画面で_タイトルへを決めると_タイトルへ戻る() {
    // 2列横並びメニューなので、右キーでも下キーでも「タイトルへ」を選べる。
    for key in [KeyCode::ArrowRight, KeyCode::ArrowDown] {
        let mut app = run_end_app();
        tap(&mut app, key);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Title);
        assert_eq!(count::<Run>(&mut app), 0);
    }
}

#[test]
fn ラン終了画面の決定は_項目の印に従い_印のない項目の古い通知は無視する() {
    let mut app = run_end_app();
    let stale = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(MenuChosen(stale));
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::RunEnd);
    // 印を持つ項目の通知は、選択の位置によらず動く。
    let to_shop = {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<ToShop>>()
            .single(world)
            .unwrap()
    };
    app.world_mut().write_message(MenuChosen(to_shop));
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Shop);
}
