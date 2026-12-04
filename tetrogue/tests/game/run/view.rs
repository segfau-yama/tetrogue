use crate::fixtures::{battle_app, go, set_run, texts};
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

mod relics {
    use crate::fixtures::{battle_app, battle_app_with_relics, texts};
    use tetrogue::game::run::view::relic_label;
    use tetrogue::game::shared::config::RelicKind;

    #[test]
    fn レリックの略号() {
        assert_eq!(relic_label(RelicKind::Srs, 1), "SRS");
        assert_eq!(relic_label(RelicKind::LockDown, 3), "LD×3");
        assert_eq!(relic_label(RelicKind::Hold, 1), "HOLD");
        assert_eq!(relic_label(RelicKind::Next, 2), "NEXT×2");
        assert_eq!(relic_label(RelicKind::SevenBag, 1), "7BAG");
        assert_eq!(relic_label(RelicKind::Ghost, 1), "GHOST");
        assert_eq!(relic_label(RelicKind::Color, 1), "COLOR");
    }

    #[test]
    fn 持っているレリックが帯の下に略号で出る() {
        let mut app = battle_app_with_relics(&[
            (RelicKind::Srs, 1),
            (RelicKind::LockDown, 6),
            (RelicKind::Hold, 1),
            (RelicKind::Next, 6),
            (RelicKind::SevenBag, 1),
            (RelicKind::Ghost, 1),
            (RelicKind::Color, 1),
        ]);
        assert!(texts(&mut app).contains(&"SRS LD×6 HOLD NEXT×6 7BAG GHOST COLOR".to_string()));
    }

    #[test]
    fn 持っているものだけが出て_何も持っていなければ行を作らない() {
        let mut app = battle_app_with_relics(&[(RelicKind::Next, 2), (RelicKind::Ghost, 1)]);
        assert!(texts(&mut app).contains(&"NEXT×2 GHOST".to_string()));
        // 何も持っていなければ、レリックの行は作らない(帯の3つの文字と、各枠の見出しだけ)。
        let mut empty = battle_app(1);
        let shown = texts(&mut empty);
        assert!(shown.contains(&"FLOOR 1".to_string()));
        assert!(!shown.iter().any(|text| text.contains('×')));
    }
}
