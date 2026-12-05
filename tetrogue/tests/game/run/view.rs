use crate::fixtures::{
    battle_app, battle_app_with_relics, count, go, grant_all, grant_cards, profile_with_relics,
    set_run, texts,
};
use std::time::Duration;
use tetrogue::game::board::component::DefeatCause;
use tetrogue::game::run::component::Run;
use tetrogue::game::save::component::Profile;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::{HeaderBar, Menu, Panel};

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
fn ラン終了画面に敗因と記録と失うものと残るものが出る() {
    let run = Run::default()
        .record(Duration::from_secs(125), 7)
        .won(300, 10)
        .won(500, 12)
        .lost(40, DefeatCause::TopOut);
    let mut app = battle_app(1);
    set_run(&mut app, run);
    go(&mut app, AppState::RunEnd);
    assert_eq!(count::<Panel>(&mut app), 2);
    let columns = {
        let world = app.world_mut();
        world.query::<&Menu>().single(world).unwrap().columns()
    };
    assert_eq!(columns, 2);

    let shown = texts(&mut app);
    assert!(has(&shown, "ラン終了"));
    assert!(has(&shown, "敗因  トップアウト"));
    assert!(has(&shown, "記録"));
    assert!(has(&shown, "到達した階  3"));
    assert!(has(&shown, "倒した敵  2"));
    assert!(has(&shown, "合計スコア  840"));
    assert!(has(&shown, "最大 REN  7"));
    assert!(has(&shown, "プレイ時間  02:05"));
    assert!(has(&shown, "失うもの"));
    assert!(has(&shown, "なし"));
    assert!(has(&shown, "残るもの"));
    assert!(has(&shown, "+22 GOLD"));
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
    let mut app = crate::fixtures::title_app();
    *app.world_mut().resource_mut::<Profile>() = Profile::default().earn(77);
    crate::fixtures::go(&mut app, AppState::Battle);
    assert!(texts(&mut app).contains(&"GOLD 77".to_string()));
}

#[test]
fn ラン終了画面の失うものには_カードとラン限りレリックだけが出る() {
    let mut app = battle_app(1);
    // 永続レリック: srs(1)、next(1)、lock_down(9: 上限5を超えたセーブ値でもパニックせず除外される)。
    *app.world_mut().resource_mut::<Profile>() =
        profile_with_relics(&[("srs", 1), ("next", 1), ("lock_down", 9)]);
    // プレイヤーに永続分 + ラン限り分を持たせる。
    // srs: 合計1(永続1 -> ラン限り0)、next: 合計3(永続1 -> ラン限り2)、hold: 合計1(永続0 -> ラン限り1)、lock_down: 合計5(永続9 -> ラン限り0)。
    grant_all(
        &mut app,
        &[("srs", 1), ("next", 3), ("hold", 1), ("lock_down", 5)],
    );
    grant_cards(&mut app, &[("combo_bonus", 2), ("b2b_bonus", 1)]);
    set_run(&mut app, Run::default().lost(0, DefeatCause::TopOut));
    go(&mut app, AppState::RunEnd);

    let shown = texts(&mut app);
    assert!(!has(&shown, "なし"), "{shown:?}");
    assert!(has(&shown, "B2B 強化 Lv1"), "{shown:?}");
    assert!(has(&shown, "REN 強化 Lv2"), "{shown:?}");
    assert!(has(&shown, "Hold(ラン限り)"), "{shown:?}");
    assert!(has(&shown, "Next 表示 ×2(ラン限り)"), "{shown:?}");
    assert!(
        !shown.iter().any(|text| text.contains("SRS")),
        "永続レリックは出ない: {shown:?}"
    );
    assert!(
        !shown.iter().any(|text| text.contains("ロックダウン")),
        "上限超えの永続レリックもパニックせず出ない: {shown:?}"
    );
}

#[test]
fn ラン終了画面の失うものが1つだけ増えた重ねられるレリックは_数なしになる() {
    let mut app = battle_app_with_relics(&[("next", 1)]);
    set_run(&mut app, Run::default().lost(0, DefeatCause::TopOut));
    go(&mut app, AppState::RunEnd);
    let shown = texts(&mut app);
    assert!(has(&shown, "Next 表示(ラン限り)"), "{shown:?}");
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
    let total = app.world().resource::<Profile>().gold();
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
