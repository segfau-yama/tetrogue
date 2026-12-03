use crate::fixtures::{frame, go, run_of, state_of, title_app};
use bevy::input::keyboard::KeyCode;
use tetrogue::game::board::component::DefeatCause;
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::schedule::AppState;

fn run_end_app() -> bevy::app::App {
    let mut app = title_app();
    app.insert_resource(Run::default().won(100, 0).lost(20, DefeatCause::TopOut));
    go(&mut app, AppState::RunEnd);
    app
}

#[test]
fn ラン終了画面で決定キーを押すと_タイトルへ戻る() {
    let mut app = run_end_app();
    assert_eq!(state_of(&app), AppState::RunEnd);
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Title);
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
fn 戻ってもランの記録は残る() {
    let mut app = run_end_app();
    frame(&mut app, 16, &[KeyCode::Enter], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(run_of(&app).total_score(), 120);
}
