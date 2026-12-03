use crate::fixtures::{battle_app, go, texts, title_app};
use tetrogue::game::board::component::DefeatCause;
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::schedule::AppState;

fn has(texts: &[String], text: &str) -> bool {
    texts.iter().any(|shown| shown == text)
}

#[test]
fn 戦闘の帯に階とボスまでの階数が出る() {
    let mut app = battle_app(1);
    let shown = texts(&mut app);
    assert!(has(&shown, "FLOOR 1"));
    assert!(has(&shown, "BOSS IN 9"));
    let shown = texts(&mut battle_app(9));
    assert!(has(&shown, "FLOOR 9"));
    assert!(has(&shown, "BOSS IN 1"));
}

#[test]
fn ボスの階の帯はボスの階と出る() {
    let shown = texts(&mut battle_app(10));
    assert!(has(&shown, "FLOOR 10"));
    assert!(has(&shown, "BOSS FLOOR"));
    assert!(!shown.iter().any(|text| text.starts_with("BOSS IN")));
}

#[test]
fn 次の階では_帯が作り直される() {
    let mut app = battle_app(9);
    app.insert_resource(
        Run::default()
            .won(0)
            .won(0)
            .won(0)
            .won(0)
            .won(0)
            .won(0)
            .won(0)
            .won(0)
            .won(0),
    );
    go(&mut app, AppState::Battle);
    let shown = texts(&mut app);
    assert!(has(&shown, "BOSS FLOOR"));
    assert!(!has(&shown, "FLOOR 9"));
}

fn run_end_texts(run: Run) -> Vec<String> {
    let mut app = title_app();
    app.insert_resource(run);
    go(&mut app, AppState::RunEnd);
    texts(&mut app)
}

#[test]
fn ラン終了画面に敗因と到達した階と倒した数と合計スコアが出る() {
    let run = Run::default()
        .won(300)
        .won(500)
        .lost(40, DefeatCause::TopOut);
    let shown = run_end_texts(run);
    assert!(has(&shown, "RUN OVER"));
    assert!(has(&shown, "CAUSE  TOP OUT"));
    assert!(has(&shown, "FLOOR REACHED  3"));
    assert!(has(&shown, "ENEMIES DEFEATED  2"));
    assert!(has(&shown, "TOTAL SCORE  840"));
}

#[test]
fn 敗因ごとの表示() {
    assert!(has(
        &run_end_texts(Run::default().lost(0, DefeatCause::BlockOut)),
        "CAUSE  BLOCK OUT"
    ));
    assert!(has(
        &run_end_texts(Run::default().lost(0, DefeatCause::LockOut)),
        "CAUSE  LOCK OUT"
    ));
}
