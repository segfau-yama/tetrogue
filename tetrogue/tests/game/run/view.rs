use crate::fixtures::{battle_app, count, go, set_run, texts};
use tetrogue::game::board::component::DefeatCause;
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::HeaderBar;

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
    set_run(
        &mut app,
        Run::default()
            .won(0, 0)
            .won(0, 0)
            .won(0, 0)
            .won(0, 0)
            .won(0, 0)
            .won(0, 0)
            .won(0, 0)
            .won(0, 0)
            .won(0, 0),
    );
    go(&mut app, AppState::Battle);
    let shown = texts(&mut app);
    assert!(has(&shown, "ボス戦"));
    assert!(!has(&shown, "FLOOR 9"));
}

fn run_end_texts(run: Run) -> Vec<String> {
    let mut app = battle_app(1);
    set_run(&mut app, run);
    go(&mut app, AppState::RunEnd);
    texts(&mut app)
}

#[test]
fn ラン終了画面に敗因と到達した階と倒した数と合計スコアが出る() {
    let run = Run::default()
        .won(300, 0)
        .won(500, 0)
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

#[test]
fn 戦闘の帯に累計のゴールドが出る() {
    use tetrogue::game::save::component::Profile;
    let mut app = crate::fixtures::title_app();
    *app.world_mut().resource_mut::<Profile>() = Profile::default().earn(77);
    crate::fixtures::go(&mut app, tetrogue::game::shared::schedule::AppState::Battle);
    assert!(crate::fixtures::texts(&mut app).contains(&"GOLD 77".to_string()));
}

#[test]
fn ラン終了画面に残るゴールドが出る() {
    let mut app = crate::fixtures::battle_app(1);
    crate::fixtures::set_run(
        &mut app,
        Run::default()
            .won(0, 10)
            .won(0, 12)
            .lost(0, DefeatCause::TopOut),
    );
    crate::fixtures::go(&mut app, tetrogue::game::shared::schedule::AppState::RunEnd);
    assert!(crate::fixtures::texts(&mut app).contains(&"残るもの  +22 GOLD".to_string()));
}

#[test]
fn 帯にライフが出て_ミスのたびに書き換わり_次の階でも戻らない() {
    use crate::fixtures::{block_spawn, frame, win_and_skip};
    let mut app = battle_app(1);
    assert!(has(&texts(&mut app), "LIFE 3"));
    block_spawn(&mut app);
    frame(&mut app, 16, &[], &[]);
    let shown = texts(&mut app);
    assert!(has(&shown, "LIFE 2"));
    assert!(!has(&shown, "LIFE 3"));
    // 止まる時間が終わって続け、敵を倒して次の階に進んでも、ライフは戻らない(帯は作り直される)。
    crate::fixtures::wait(&mut app, 1600);
    win_and_skip(&mut app, 100);
    let shown = texts(&mut app);
    assert!(has(&shown, "FLOOR 2"));
    assert!(has(&shown, "LIFE 2"));
}

#[test]
fn 獲得画面の見出しに_クリアした階と_得たゴールドと累計が出る() {
    use crate::fixtures::{run_of, win};
    let mut app = battle_app(1);
    win(&mut app, 100);
    assert_eq!(count::<HeaderBar>(&mut app), 1);
    let shown = texts(&mut app);
    let gold = run_of(&mut app).last_gold();
    assert!(gold > 0);
    let total = app
        .world()
        .resource::<tetrogue::game::save::component::Profile>()
        .gold();
    assert!(has(&shown, "FLOOR 1 クリア"), "{shown:?}");
    assert!(
        has(&shown, &format!("+{gold} GOLD (計 {total})")),
        "{shown:?}"
    );
}

#[test]
fn ラン終了画面に_ショップへとタイトルへの項目が出る() {
    let shown = run_end_texts(Run::default().lost(0, DefeatCause::TopOut));
    assert!(has(&shown, "ショップへ"), "{shown:?}");
    assert!(has(&shown, "タイトルへ"), "{shown:?}");
}
