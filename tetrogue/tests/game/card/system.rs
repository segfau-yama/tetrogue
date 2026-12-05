use crate::fixtures::{
    battle_app, battle_app_with_relics, cards_of, count, frame, grant_cards, player, select_last,
    set_cards, set_group, state_of, tap, to_reward, win,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::collections::BTreeSet;
use tetrogue::game::card::component::{Offers, Pick, Skip};
use tetrogue::game::shared::component::{Caption, Card, Group, InstanceOf, Limit};
use tetrogue::game::shared::message::MenuChosen;
use tetrogue::game::shared::schedule::AppState;
use tetrogue::game::shared::ui::component::{Menu, MenuItem};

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
        let mut app = to_reward(&[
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
        let mut app = to_reward(&[("a", 5, 0), ("b", 5, 0), ("c", 5, 0)]);
        assert_eq!(offered(&mut app), ["a", "b", "c"]);
    }
}

#[test]
fn スピン強化は_何度提示しても_1回に1枚までで_ほかのカードと合わせて3枚出る() {
    // 定義は、本物(スピン組、代償組、REN・B2B・PC の 5 候補)。
    let mut with_spin = 0;
    for _ in 0..60 {
        let mut app = battle_app(1);
        win(&mut app, 100);
        let names = offered(&mut app);
        let spins = names
            .iter()
            .filter(|name| name.starts_with("spin_"))
            .count();
        assert!(spins <= 1, "{names:?}");
        assert_eq!(names.len(), 3, "{names:?}");
        with_spin += spins;
    }
    // 組は1つの候補として数えるので、スピンは約 3/5 の提示に出る(5つの候補から3つを選ぶため)。
    assert!((18..=54).contains(&with_spin), "{with_spin}");
}

#[test]
fn 代償つきカードは4種すべて同じ組に入り_1回に1枚までで_1枚限りのものは取ると出なくなる() {
    let mut app = battle_app(1);
    let world = app.world_mut();
    let mut tradeoffs = world
        .query_filtered::<(&Name, &Limit, &Caption, &Group), With<Card>>()
        .iter(world)
        .filter(|(_, _, _, group)| group.name() == "tradeoff")
        .map(|(name, limit, caption, _)| (name.as_str().to_string(), limit.get(), *caption))
        .collect::<Vec<_>>();
    tradeoffs.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        tradeoffs
            .iter()
            .map(|(name, limit, _)| (name.as_str(), *limit))
            .collect::<Vec<_>>(),
        vec![
            ("tradeoff_block_hold", 1),
            ("tradeoff_fast_fall", 5),
            ("tradeoff_no_rotate_ccw", 1),
            ("tradeoff_start_lines", 5),
        ]
    );
    let distinct = |texts: Vec<&str>| texts.iter().collect::<BTreeSet<_>>().len();
    assert_eq!(distinct(tradeoffs.iter().map(|t| t.2.name()).collect()), 4);
    assert_eq!(distinct(tradeoffs.iter().map(|t| t.2.short()).collect()), 4);

    // 1回の提示に代償カードは1枚まで。5候補から3枚なので約 3/5 の提示に出る。
    let mut with_tradeoff = 0;
    for _ in 0..60 {
        let mut app = battle_app(1);
        win(&mut app, 100);
        let names = offered(&mut app);
        let count = names
            .iter()
            .filter(|name| name.starts_with("tradeoff_"))
            .count();
        assert!(count <= 1, "{names:?}");
        assert_eq!(names.len(), 3, "{names:?}");
        with_tradeoff += count;
    }
    assert!((18..=54).contains(&with_tradeoff), "{with_tradeoff}");

    // 1枚限りの代償カードを取ると、以降の提示には出ない。
    for _ in 0..30 {
        let mut app = battle_app(1);
        grant_cards(
            &mut app,
            &[("tradeoff_no_rotate_ccw", 1), ("tradeoff_block_hold", 1)],
        );
        win(&mut app, 100);
        let names = offered(&mut app);
        assert!(!names.contains(&"tradeoff_no_rotate_ccw".to_string()));
        assert!(!names.contains(&"tradeoff_block_hold".to_string()));
    }
}

#[test]
fn 候補が3枚より少ないなら_ある分だけ提示する() {
    let mut app = to_reward(&[("a", 5, 0), ("b", 5, 0)]);
    assert_eq!(offered(&mut app), ["a", "b"]);
    let mut app = to_reward(&[("a", 5, 0)]);
    assert_eq!(offered(&mut app), ["a"]);
}

#[test]
fn 上限に達したカードは_候補に出ない() {
    for _ in 0..20 {
        let mut app = to_reward(&[("a", 2, 2), ("b", 5, 4), ("c", 1, 1), ("d", 5, 0)]);
        assert_eq!(offered(&mut app), ["b", "d"]);
    }
}

#[test]
fn 決定すると_そのカードを持ち_戦闘へ進む() {
    let mut app = to_reward(&[("a", 5, 0), ("b", 5, 1)]);
    // 3列グリッドの先頭は a。右へ動かして b を決める。
    tap(&mut app, KeyCode::ArrowRight);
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
fn 画面の_entity_は_獲得画面を出ると消える() {
    let mut app = to_reward(&[("a", 5, 0)]);
    // カード1枚と、スキップ。
    assert_eq!(count::<MenuItem>(&mut app), 2);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<MenuItem>(&mut app), 0);
    assert_eq!(count::<Pick>(&mut app), 0);
    assert_eq!(count::<Offers>(&mut app), 0);
}

#[test]
fn カードの画面は_pick_も_skip_もない項目の決定を無視する() {
    let mut app = to_reward(&[("a", 5, 0)]);
    // 項目ではないものと、もうない項目の通知を流す。
    let stale = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(MenuChosen(stale));
    app.world_mut()
        .write_message(MenuChosen(Entity::PLACEHOLDER));
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Reward);
    assert!(cards_of(&mut app).is_empty());
}

#[test]
fn 候補がなくても_獲得画面にはスキップだけが並び_決定すると戦闘へ進む() {
    let mut app = battle_app(1);
    set_cards(&mut app, &[("a", 1, 1)]);
    win(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Reward);
    assert_eq!(count::<Offers>(&mut app), 1);
    assert_eq!(count::<Pick>(&mut app), 0);
    assert_eq!(count::<Skip>(&mut app), 1);
    assert_eq!(count::<MenuItem>(&mut app), 1);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(cards_of(&mut app).get("a"), Some(&1));
}

#[test]
fn スキップを決めると_カードを取らずに戦闘へ進む() {
    let mut app = to_reward(&[("a", 5, 0), ("b", 5, 0)]);
    // スキップは最後の項目。
    select_last(&mut app);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert!(cards_of(&mut app).values().all(|&owned| owned == 0));
}

#[test]
fn どの列のカードからでも_下キーでスキップに降りる() {
    for column in 0..3 {
        let mut app = to_reward(&[("a", 5, 0), ("b", 5, 0), ("c", 5, 0)]);
        for _ in 0..column {
            tap(&mut app, KeyCode::ArrowRight);
        }
        tap(&mut app, KeyCode::ArrowDown);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        assert!(cards_of(&mut app).values().all(|&owned| owned == 0));
    }
}

#[test]
fn 決定の動作は_項目の印に従い_並びの位置には従わない() {
    // スキップを先頭に並べ替える。先頭(スキップ)を決めても取らず、2番目(カード)を決めると取る。
    let reorder = |app: &mut App| {
        let world = app.world_mut();
        let menu = world
            .query_filtered::<Entity, With<Menu>>()
            .single(world)
            .unwrap();
        let mut items = world.get::<Children>(menu).unwrap().to_vec();
        items.reverse();
        world.entity_mut(menu).replace_children(&items);
    };
    let mut app = to_reward(&[("a", 5, 0)]);
    reorder(&mut app);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(cards_of(&mut app).get("a"), None);
    let mut app = to_reward(&[("a", 5, 0)]);
    reorder(&mut app);
    tap(&mut app, KeyCode::ArrowRight);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(cards_of(&mut app).get("a"), Some(&1));
}

#[test]
fn 勝つたびに_獲得画面_戦闘の順に進む() {
    let mut app = battle_app(1);
    set_cards(&mut app, &[("a", 5, 0)]);
    for owned in 1..=2 {
        win(&mut app, 100);
        assert_eq!(state_of(&app), AppState::Reward);
        tap(&mut app, KeyCode::Enter);
        frame(&mut app, 16, &[], &[]);
        assert_eq!(state_of(&app), AppState::Battle);
        assert_eq!(cards_of(&mut app).get("a"), Some(&owned));
    }
}

#[test]
fn 獲得画面は_メニューを1つだけ持つ() {
    let mut app = battle_app_with_relics(&[]);
    win(&mut app, 100);
    assert_eq!(count::<Menu>(&mut app), 1);
}
