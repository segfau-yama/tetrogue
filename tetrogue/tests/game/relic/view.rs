use crate::fixtures::{
    LIMITS, all_but, battle_app, battle_app_with_relics, count, frame, state_of, tap, texts, win,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::relic::component::{RelicBar, Skip, Take};
use tetrogue::game::run::component::Banner;
use tetrogue::game::shared::layout::{BANNER_HEIGHT, NORMAL_COLOR, SELECTED_COLOR};
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::MenuItem;

fn has(texts: &[String], text: &str) -> bool {
    texts.iter().any(|shown| shown == text)
}

/// `T` の印の項目の(文字、色)。
fn item<T: Component>(app: &mut App) -> (String, Color) {
    let world = app.world_mut();
    world
        .query_filtered::<(&Text, &TextColor), (With<MenuItem>, With<T>)>()
        .single(world)
        .map(|(text, color)| (text.0.clone(), color.0))
        .expect("項目がある")
}

/// `name` だけが取れるレリックの持ち物(`owned` 個持っている)で、獲得画面を開く。
fn reward_app(name: &str, owned: u32) -> App {
    let mut app = battle_app_with_relics(&all_but(name, owned));
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Reward);
    app
}

#[test]
fn 獲得画面に見出しと名前と説明と変化と項目が出る() {
    let mut app = reward_app("srs", 0);
    let shown = texts(&mut app);
    assert!(has(&shown, "レリック獲得"));
    assert!(has(&shown, "SRS"));
    assert!(has(&shown, "回転で壁蹴りができる"));
    assert!(has(&shown, "SRS なし → あり"));
    assert!(has(&shown, "> 取る"));
    assert!(has(&shown, "取らない"));
}

#[test]
fn 選んでいる項目だけ色と矢印が違い_選択が変わると更新される() {
    let mut app = reward_app("hold", 0);
    assert_eq!(
        item::<Take>(&mut app),
        ("> 取る".to_string(), SELECTED_COLOR)
    );
    assert_eq!(
        item::<Skip>(&mut app),
        ("取らない".to_string(), NORMAL_COLOR)
    );
    tap(&mut app, KeyCode::ArrowDown);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(item::<Take>(&mut app), ("取る".to_string(), NORMAL_COLOR));
    assert_eq!(
        item::<Skip>(&mut app),
        ("> 取らない".to_string(), SELECTED_COLOR)
    );
}

#[test]
fn 重ねられるレリックは_数の変化が_n_から_n_足した形で出る() {
    let mut app = reward_app("next", 1);
    assert!(has(&texts(&mut app), "Next 表示 ×1 → ×2"));
    let mut app = reward_app("next", 5);
    assert!(has(&texts(&mut app), "Next 表示 ×5 → ×6"));
    let mut app = reward_app("lock_down", 0);
    assert!(has(&texts(&mut app), "ロックダウン ×0 → ×1"));
    assert!(!has(&texts(&mut app), "ロックダウン なし → あり"));
}

#[test]
fn 重ねられないレリックは_なしからありへの変化が出る() {
    for (name, label) in [("color", "ミノの色"), ("seven_bag", "7種1巡")] {
        let mut app = reward_app(name, 0);
        assert!(has(&texts(&mut app), &format!("{label} なし → あり")));
    }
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
    tap(&mut battle, KeyCode::Enter);
    frame(&mut battle, 16, &[], &[]);
    assert!(has(&texts(&mut battle), "FLOOR 2"));
}

#[test]
fn 持っているレリックが帯の下に略号で出る_名前の順() {
    let mut app = battle_app_with_relics(&LIMITS);
    assert!(has(
        &texts(&mut app),
        "COLOR GHOST HOLD LD×5 NEXT×6 7BAG SRS"
    ));
    assert_eq!(count::<RelicBar>(&mut app), 1);
}

#[test]
fn 持っているものだけが出て_何も持っていなければ行を作らない() {
    let mut app = battle_app_with_relics(&[("next", 2), ("ghost", 1)]);
    assert!(has(&texts(&mut app), "GHOST NEXT×2"));
    let mut app = battle_app_with_relics(&[("lock_down", 1)]);
    assert!(has(&texts(&mut app), "LD×1"));
    // 何も持っていなければ、レリックの行は作らない(帯の3つの文字と、各枠の見出しだけ)。
    let mut empty = battle_app(1);
    assert_eq!(count::<RelicBar>(&mut empty), 0);
    let shown = texts(&mut empty);
    assert!(has(&shown, "FLOOR 1"));
    assert!(!shown.iter().any(|text| text.contains('×')));
}

#[test]
fn 帯の行は_戦闘が終わると消え_次の戦闘で持ち物から作り直される() {
    let mut app = battle_app_with_relics(&[("srs", 1)]);
    assert!(has(&texts(&mut app), "SRS"));
    win(&mut app, 100);
    assert_eq!(count::<RelicBar>(&mut app), 0);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<RelicBar>(&mut app), 1);
}

#[test]
fn 持っているレリックの行は_帯の下端より下にある() {
    let mut app = battle_app_with_relics(&[("srs", 1)]);
    let world = app.world_mut();
    let banner = world
        .query_filtered::<&Transform, With<Banner>>()
        .single(world)
        .unwrap()
        .translation
        .y;
    let bar = world
        .query_filtered::<&Transform, With<RelicBar>>()
        .single(world)
        .unwrap()
        .translation
        .y;
    assert!(bar + 18.0 <= banner - BANNER_HEIGHT / 2.0, "{bar} {banner}");
}
