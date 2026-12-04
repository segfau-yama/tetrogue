use crate::fixtures::{
    LIMITS, battle_app, battle_app_with_relics, cards_of, count, frame, player, set_cards,
    set_group, state_of, step_of, tap, to_card_step, win,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use tetrogue::game::card::component::Pick;
use tetrogue::game::relic::component::Take;
use tetrogue::game::shared::component::{Card, InstanceOf};
use tetrogue::game::shared::message::MenuChosen;
use tetrogue::game::shared::schedule::{AppState, RewardStep};
use tetrogue::game::shared::ui::component::MenuItem;

/// 提示されているカードの名前(`Name` の順)。
fn offered(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut names = world
        .query::<&Pick>()
        .iter(world)
        .map(|pick| pick.definition())
        .collect::<Vec<_>>()
        .into_iter()
        .map(|definition| world.get::<Name>(definition).unwrap().as_str().to_string())
        .collect::<Vec<_>>();
    names.sort();
    names
}

#[test]
fn 候補が3枚より多いなら_3枚を重ならずに提示する() {
    for _ in 0..20 {
        let mut app = to_card_step(&[
            ("a", 5, 0),
            ("b", 5, 0),
            ("c", 5, 0),
            ("d", 5, 0),
            ("e", 5, 0),
        ]);
        let names = offered(&mut app);
        assert_eq!(names.len(), 3, "{names:?}");
        let mut unique = names.clone();
        unique.dedup();
        assert_eq!(unique, names);
    }
}

#[test]
fn 同じ組のカードは_1回の提示に1枚まで() {
    for _ in 0..30 {
        let mut app = battle_app(1);
        set_cards(
            &mut app,
            &[
                ("a", 5, 0),
                ("b", 5, 0),
                ("c", 5, 0),
                ("d", 5, 0),
                ("e", 5, 0),
            ],
        );
        set_group(&mut app, &["a", "b", "c"], "g");
        win(&mut app, 100);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        // 組のない d と e は必ず出て、組の a・b・c からは1枚だけ。
        let names = offered(&mut app);
        assert_eq!(names.len(), 3, "{names:?}");
        assert!(names.contains(&"d".to_string()) && names.contains(&"e".to_string()));
        let members = names
            .iter()
            .filter(|name| "abc".contains(name.as_str()))
            .count();
        assert_eq!(members, 1, "{names:?}");
    }
}

#[test]
fn 組のない定義は_制限されない() {
    for _ in 0..10 {
        let mut app = to_card_step(&[("a", 5, 0), ("b", 5, 0), ("c", 5, 0)]);
        assert_eq!(offered(&mut app), ["a", "b", "c"]);
    }
}

#[test]
fn スピン強化は_何度提示しても_1回に1枚までで_ほかのカードと合わせて3枚出る() {
    // 定義は、本物(スピン 7 枚と、REN・B2B・PC の 3 枚)。
    let mut with_spin = 0;
    for _ in 0..40 {
        let mut app = battle_app(1);
        win(&mut app, 100);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        let names = offered(&mut app);
        let spins = names
            .iter()
            .filter(|name| name.starts_with("spin_"))
            .count();
        assert!(spins <= 1, "{names:?}");
        assert_eq!(names.len(), 3, "{names:?}");
        with_spin += spins;
    }
    // 組は1つの候補として数えるので、スピンは約 3/4 の提示に出る(4つの候補から3つを選ぶため)。
    assert!((15..=40).contains(&with_spin), "{with_spin}");
}

#[test]
fn 候補が3枚より少ないなら_ある分だけ提示する() {
    let mut app = to_card_step(&[("a", 5, 0), ("b", 5, 0)]);
    assert_eq!(offered(&mut app), ["a", "b"]);
    let mut app = to_card_step(&[("a", 5, 0)]);
    assert_eq!(offered(&mut app), ["a"]);
}

#[test]
fn 上限に達したカードは_候補に出ない() {
    for _ in 0..20 {
        let mut app = to_card_step(&[("a", 2, 2), ("b", 5, 4), ("c", 1, 1), ("d", 5, 0)]);
        assert_eq!(offered(&mut app), ["b", "d"]);
    }
}

#[test]
fn 決定すると_そのカードを持ち_戦闘へ進む() {
    let mut app = to_card_step(&[("a", 5, 0), ("b", 5, 1)]);
    // 先頭は a。下へ動かして b を決める。
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(cards_of(&mut app).get("b"), Some(&2));
    assert_eq!(cards_of(&mut app).get("a"), None);
    // 持っているカードは、プレイヤーの子で、定義の複製。
    let player = player(&mut app);
    let world = app.world_mut();
    let owned = world
        .query_filtered::<(&ChildOf, &InstanceOf), With<Card>>()
        .iter(world)
        .filter(|(child_of, _)| child_of.parent() == player)
        .count();
    assert_eq!(owned, 2);
}

#[test]
fn 画面の_entity_は_段を出ると消える() {
    let mut app = to_card_step(&[("a", 5, 0)]);
    assert_eq!(count::<MenuItem>(&mut app), 1);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<MenuItem>(&mut app), 0);
    assert_eq!(count::<Pick>(&mut app), 0);
}

#[test]
fn カードの段は_pick_のない項目の決定を無視する() {
    let mut app = to_card_step(&[("a", 5, 0)]);
    // レリックの段の項目の古い通知(項目はもうない、または印が違う)を流す。
    let stale = app.world_mut().spawn(Take).id();
    app.world_mut().write_message(MenuChosen(stale));
    app.world_mut()
        .write_message(MenuChosen(Entity::PLACEHOLDER));
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
    assert_eq!(step_of(&app), RewardStep::Card);
    assert!(cards_of(&mut app).is_empty());
}

#[test]
fn 候補がなければ_カードの段はすぐ戦闘へ進む() {
    let mut app = battle_app(1);
    set_cards(&mut app, &[("a", 1, 1)]);
    win(&mut app, 100);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<Pick>(&mut app), 0);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(cards_of(&mut app).get("a"), Some(&1));
}

#[test]
fn レリックの段は取る_取らない_候補なしのどれでも_カードの段へ進む() {
    // 取る。
    let mut app = battle_app(1);
    set_cards(&mut app, &[("a", 5, 0)]);
    win(&mut app, 100);
    assert_eq!(step_of(&app), RewardStep::Relic);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(step_of(&app), RewardStep::Card);
    // 取らない。
    let mut app = battle_app(1);
    set_cards(&mut app, &[("a", 5, 0)]);
    win(&mut app, 100);
    let keys = [KeyCode::ArrowDown, KeyCode::Enter];
    frame(&mut app, 16, &keys, &keys);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(step_of(&app), RewardStep::Card);
    // レリックの候補なし(自動スキップ)。
    let mut app = battle_app_with_relics(&LIMITS);
    set_cards(&mut app, &[("a", 5, 0)]);
    win(&mut app, 100);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(step_of(&app), RewardStep::Card);
    assert_eq!(count::<Pick>(&mut app), 1);
}

#[test]
fn 勝つたびに_レリックの段_カードの段_戦闘の順に進む() {
    let mut app = battle_app(1);
    set_cards(&mut app, &[("a", 5, 0)]);
    for owned in 1..=2 {
        win(&mut app, 100);
        assert_eq!(state_of(&app), AppState::Reward);
        assert_eq!(step_of(&app), RewardStep::Relic);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(step_of(&app), RewardStep::Card);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_eq!(cards_of(&mut app).get("a"), Some(&owned));
    }
}
