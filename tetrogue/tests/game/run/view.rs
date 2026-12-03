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
    assert!(has(&shown, "ボスまで9階"));
    let shown = texts(&mut battle_app(9));
    assert!(has(&shown, "FLOOR 9"));
    assert!(has(&shown, "ボスまで1階"));
}

#[test]
fn ボスの階の帯はボスの階と出る() {
    let shown = texts(&mut battle_app(10));
    assert!(has(&shown, "FLOOR 10"));
    assert!(has(&shown, "ボス戦"));
    assert!(!shown.iter().any(|text| text.starts_with("ボスまで")));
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
    assert!(has(&shown, "ボス戦"));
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
    assert!(has(&shown, "ラン終了"));
    assert!(has(&shown, "敗因  トップアウト"));
    assert!(has(&shown, "到達した階  3"));
    assert!(has(&shown, "倒した敵  2"));
    assert!(has(&shown, "合計スコア  840"));
}

#[test]
fn 敗因ごとの表示() {
    assert!(has(
        &run_end_texts(Run::default().lost(0, DefeatCause::BlockOut)),
        "敗因  ブロックアウト"
    ));
    assert!(has(
        &run_end_texts(Run::default().lost(0, DefeatCause::LockOut)),
        "敗因  ロックアウト"
    ));
}
