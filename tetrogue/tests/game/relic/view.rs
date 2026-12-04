use crate::fixtures::{
    all_but, battle_app, battle_app_with_relics, frame, state_of, tap, texts, win,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::relic::component::{Decision, RewardItem};
use tetrogue::game::relic::view::{relic_change, relic_description, relic_name};
use tetrogue::game::shared::config::{RelicConfig, RelicKind};
use tetrogue::game::shared::layout::{NORMAL_COLOR, SELECTED_COLOR};
use tetrogue::game::shared::schedule::AppState;

fn has(texts: &[String], text: &str) -> bool {
    texts.iter().any(|shown| shown == text)
}

fn item(app: &mut App, decision: Decision) -> (String, Color) {
    let world = app.world_mut();
    world
        .query::<(&RewardItem, &Text, &TextColor)>()
        .iter(world)
        .find(|(item, _, _)| item.0 == decision)
        .map(|(_, text, color)| (text.0.clone(), color.0))
        .expect("項目がある")
}

/// `kind` だけが取れるレリックの持ち物(`owned` 個持っている)で、獲得画面を開く。
fn reward_app(kind: RelicKind, owned: u32) -> App {
    let mut app = battle_app_with_relics(&all_but(kind, owned));
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::RelicReward);
    app
}

#[test]
fn 獲得画面に見出しと名前と説明と変化と項目が出る() {
    let mut app = reward_app(RelicKind::Srs, 0);
    let shown = texts(&mut app);
    let config = RelicConfig::load();
    assert!(has(&shown, "レリック獲得"));
    assert!(has(&shown, "SRS"));
    assert!(has(&shown, &relic_description(RelicKind::Srs, &config)));
    assert!(has(&shown, "SRS なし → あり"));
    assert!(has(&shown, "> 取る"));
    assert!(has(&shown, "取らない"));
}

#[test]
fn 選んでいる項目だけ色と矢印が違い_選択が変わると更新される() {
    let mut app = reward_app(RelicKind::Hold, 0);
    assert_eq!(
        item(&mut app, Decision::Take),
        ("> 取る".to_string(), SELECTED_COLOR)
    );
    assert_eq!(
        item(&mut app, Decision::Skip),
        ("取らない".to_string(), NORMAL_COLOR)
    );
    tap(&mut app, KeyCode::ArrowDown);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(
        item(&mut app, Decision::Take),
        ("取る".to_string(), NORMAL_COLOR)
    );
    assert_eq!(
        item(&mut app, Decision::Skip),
        ("> 取らない".to_string(), SELECTED_COLOR)
    );
}

#[test]
fn next_は_数の変化が出る() {
    let mut app = reward_app(RelicKind::Next, 1);
    assert!(has(&texts(&mut app), "Next 表示 1 → 2"));
}

#[test]
fn ロックダウンは_やり直しの回数の変化が出る() {
    let mut app = reward_app(RelicKind::LockDown, 1);
    assert!(has(&texts(&mut app), "ロックダウン やり直し 0 → 3 回"));
    let mut app = reward_app(RelicKind::LockDown, 0);
    assert!(has(&texts(&mut app), "ロックダウン やり直し なし → 0 回"));
}

#[test]
fn 獲得画面に入ると_戦闘の画面の文字は消えている() {
    let mut battle = battle_app(1);
    assert!(has(&texts(&mut battle), "FLOOR 1"));
    win(&mut battle, 100);
    let shown = texts(&mut battle);
    assert!(!shown.iter().any(|text| text.starts_with("FLOOR")));
    // 次の階の戦闘に入ると、帯が作り直される。
    tap(&mut battle, KeyCode::Enter);
    frame(&mut battle, 16, &[], &[]);
    assert!(has(&texts(&mut battle), "FLOOR 2"));
}

#[test]
fn 名前と説明と変化は_種類ごとに決まる() {
    let config = RelicConfig::load();
    let names = RelicKind::ALL.map(relic_name);
    assert!(names.iter().all(|name| !name.is_empty()));
    assert_eq!(
        names
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        RelicKind::ALL.len()
    );
    assert!(relic_description(RelicKind::LockDown, &config).contains("0.5秒"));
    assert!(relic_description(RelicKind::LockDown, &config).contains("3回"));
    assert_eq!(
        relic_change(RelicKind::Color, 0, &config),
        "ミノの色 なし → あり"
    );
    assert_eq!(relic_change(RelicKind::Next, 5, &config), "Next 表示 5 → 6");
}
