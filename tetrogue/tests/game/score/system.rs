use crate::fixtures::{app, battle_app, count, go, grant_cards, player, score_of, table_of};
use bevy::prelude::*;
use tetrogue::game::core::models::score_board::ScoreTable;
use tetrogue::game::score::component::{B2bBonus, ComboBonus, PerfectClearBonus, SpinBonus};
use tetrogue::game::shared::component::{Caption, Card, Limit};
use tetrogue::game::shared::schedule::AppState;

/// カードを `level` 枚持って、戦闘を作り直したときの点数表。
fn table_at(card: &str, level: u32) -> ScoreTable {
    let mut app = battle_app(1);
    grant_cards(&mut app, &[(card, level)]);
    go(&mut app, AppState::Battle);
    table_of(&mut app)
}

#[test]
fn カードがなければ_点数表は既定値のまま() {
    let mut app = app();
    assert_eq!(table_of(&mut app), ScoreTable::default());
    assert_eq!(score_of(&mut app).table(), ScoreTable::default());
}

#[test]
fn スピン強化は_レベルごとにスピンの点数が_20_パーセントずつ増える() {
    let base = ScoreTable::default();
    for level in 0..=5 {
        let table = table_at("spin_bonus", level);
        let percent = 100 + 20 * level as u64;
        assert_eq!(
            table,
            base.with_spin_points(base.spin_points().map(|points| points * percent / 100)),
            "{level}"
        );
    }
    assert_eq!(
        table_at("spin_bonus", 0).spin_points(),
        [400, 800, 1200, 1600]
    );
    assert_eq!(
        table_at("spin_bonus", 1).spin_points(),
        [480, 960, 1440, 1920]
    );
    assert_eq!(
        table_at("spin_bonus", 5).spin_points(),
        [800, 1600, 2400, 3200]
    );
}

#[test]
fn ren_強化は_レベルごとにコンボの加点が_20_パーセントずつ増える() {
    let base = ScoreTable::default();
    for (level, expected) in [(0, 50), (1, 60), (2, 70), (3, 80), (4, 90), (5, 100)] {
        assert_eq!(
            table_at("combo_bonus", level),
            base.with_combo_points(expected),
            "{level}"
        );
    }
}

#[test]
fn b2b_強化は_倍率の上乗せの部分だけが増える() {
    let base = ScoreTable::default();
    for (level, expected) in [(0, 150), (1, 160), (2, 170), (3, 180), (4, 190), (5, 200)] {
        assert_eq!(
            table_at("b2b_bonus", level),
            base.with_b2b_percent(expected),
            "{level}"
        );
    }
}

#[test]
fn パーフェクトクリア強化は_通常と_b2b_の_4_ライン消去の両方が増える() {
    let base = ScoreTable::default();
    for level in 0..=5 {
        let percent = 100 + 20 * level as u64;
        assert_eq!(
            table_at("perfect_clear_bonus", level),
            base.with_perfect_clear_points(
                base.perfect_clear_points()
                    .map(|points| points * percent / 100),
                base.perfect_clear_b2b_quad_points() * percent / 100,
            ),
            "{level}"
        );
    }
    let top = table_at("perfect_clear_bonus", 5);
    assert_eq!(top.perfect_clear_points(), [1600, 2400, 3600, 4000]);
    assert_eq!(top.perfect_clear_b2b_quad_points(), 6400);
}

#[test]
fn 全部のカードは_同時に持っても_それぞれの項目だけを変える() {
    let mut app = battle_app(1);
    grant_cards(
        &mut app,
        &[
            ("spin_bonus", 1),
            ("combo_bonus", 2),
            ("b2b_bonus", 3),
            ("perfect_clear_bonus", 5),
        ],
    );
    go(&mut app, AppState::Battle);
    let base = ScoreTable::default();
    let expected = base
        .with_spin_points([480, 960, 1440, 1920])
        .with_combo_points(70)
        .with_b2b_percent(180)
        .with_perfect_clear_points([1600, 2400, 3600, 4000], 6400);
    assert_eq!(table_of(&mut app), expected);
    assert_eq!(score_of(&mut app).table(), expected);
    // 基礎点は変わらない。
    assert_eq!(table_of(&mut app).line_points(), base.line_points());
}

#[test]
fn 戦闘の開始を何回流しても_同じ点数表になり_カードを手放すと既定値に戻る() {
    let mut app = battle_app(1);
    grant_cards(&mut app, &[("spin_bonus", 3), ("b2b_bonus", 2)]);
    go(&mut app, AppState::Battle);
    let once = table_of(&mut app);
    go(&mut app, AppState::Battle);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app), once);
    assert_ne!(once, ScoreTable::default());
    // 持っているカード(`Player` の子)を手放すと、次の戦闘では既定値に戻る。
    let player = player(&mut app);
    let world = app.world_mut();
    let owned = world
        .query_filtered::<(Entity, &ChildOf), With<Card>>()
        .iter(world)
        .filter(|(_, child_of)| child_of.parent() == player)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    owned.into_iter().for_each(|entity| {
        world.despawn(entity);
    });
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app), ScoreTable::default());
}

#[test]
fn 定義は_レベルに数えられない() {
    let mut app = battle_app(1);
    // 定義は効果の部品を持つが、`Player` の子ではない。
    assert_eq!(count::<SpinBonus>(&mut app), 1);
    assert_eq!(count::<ComboBonus>(&mut app), 1);
    assert_eq!(count::<B2bBonus>(&mut app), 1);
    assert_eq!(count::<PerfectClearBonus>(&mut app), 1);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app), ScoreTable::default());
}

#[test]
fn カードの定義は_最大レベル5で_1レベルあたり20パーセントで_説明にもそれが出る() {
    let mut app = battle_app(1);
    let world = app.world_mut();
    let limits = world
        .query_filtered::<&Limit, With<Card>>()
        .iter(world)
        .map(|limit| limit.get())
        .collect::<Vec<_>>();
    assert_eq!(limits, [5; 4]);
    let percents = [
        (
            world
                .query::<(&SpinBonus, &Caption)>()
                .single(world)
                .unwrap()
                .0
                .percent(),
            world
                .query::<(&SpinBonus, &Caption)>()
                .single(world)
                .unwrap()
                .1
                .text(),
        ),
        (
            world
                .query::<(&ComboBonus, &Caption)>()
                .single(world)
                .unwrap()
                .0
                .percent(),
            world
                .query::<(&ComboBonus, &Caption)>()
                .single(world)
                .unwrap()
                .1
                .text(),
        ),
        (
            world
                .query::<(&B2bBonus, &Caption)>()
                .single(world)
                .unwrap()
                .0
                .percent(),
            world
                .query::<(&B2bBonus, &Caption)>()
                .single(world)
                .unwrap()
                .1
                .text(),
        ),
        (
            world
                .query::<(&PerfectClearBonus, &Caption)>()
                .single(world)
                .unwrap()
                .0
                .percent(),
            world
                .query::<(&PerfectClearBonus, &Caption)>()
                .single(world)
                .unwrap()
                .1
                .text(),
        ),
    ];
    for (percent, text) in percents {
        assert_eq!(percent, 20);
        assert!(text.contains(&format!("+{percent}%")), "{text}");
    }
}

#[test]
fn カードがなければ_戦闘の開始で_効果の項目は既定値に戻り_ほかの項目は残る() {
    let base = ScoreTable::default();
    let custom = ScoreTable::new(
        [0, 200, 400, 600, 900],
        base.spin_points(),
        base.perfect_clear_points(),
        base.perfect_clear_b2b_quad_points(),
        80,
        base.b2b_percent(),
    );
    let mut app = battle_app(1);
    let player = player(&mut app);
    app.world_mut().entity_mut(player).insert(custom);
    go(&mut app, AppState::Battle);
    let table = table_of(&mut app);
    assert_eq!(table.combo_points(), 50);
    assert_eq!(table.line_points(), [0, 200, 400, 600, 900]);
    assert_eq!(table, custom.with_combo_points(50));
}

#[test]
fn プレイヤーに点数表の既定値が付く() {
    let mut app = app();
    assert_eq!(table_of(&mut app), ScoreTable::default());
}

#[test]
fn 勝ったあとのカードの段には_スコア強化の4枚から3枚が出て_選ぶと次の戦闘に効く() {
    use crate::fixtures::{frame, step_of, tap, win};
    use bevy::input::keyboard::KeyCode;
    use tetrogue::game::card::component::Pick;
    use tetrogue::game::shared::schedule::RewardStep;
    let mut app = battle_app(1);
    win(&mut app, 100);
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_eq!(step_of(&app), RewardStep::Card);
    assert_eq!(count::<Pick>(&mut app), 3);
    // 選んだカードが 1 レベルになり、次の戦闘の点数表に反映される。
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_ne!(table_of(&mut app), ScoreTable::default());
    assert_eq!(score_of(&mut app).table(), table_of(&mut app));
}
