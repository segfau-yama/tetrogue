use crate::fixtures::{app, battle_app, count, go, grant_cards, player, score_of, table_of};
use bevy::prelude::*;
use std::collections::BTreeSet;
use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::core::models::score_board::ScoreTable;
use tetrogue::game::score::component::{
    B2bBonus, ClearBonus, ComboBonus, PerfectClearBonus, SpinBonus,
};
use tetrogue::game::shared::component::{Caption, Card, Group, Limit};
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

/// スピン強化の名前(`Name`)と、その種類。
const SPINS: [(&str, MinoKind); 7] = [
    ("spin_i", MinoKind::I),
    ("spin_o", MinoKind::O),
    ("spin_t", MinoKind::T),
    ("spin_s", MinoKind::S),
    ("spin_z", MinoKind::Z),
    ("spin_j", MinoKind::J),
    ("spin_l", MinoKind::L),
];

#[test]
fn スピン強化は_レベルごとに_その種類のスピンの点数だけが_20_パーセントずつ増える() {
    let base = ScoreTable::default();
    for (name, kind) in SPINS {
        for level in 0..=5 {
            assert_eq!(
                table_at(name, level),
                base.with_spin_percent(kind, 100 + 20 * u64::from(level)),
                "{name} {level}"
            );
        }
    }
    // 点数の表そのものは変わらない。倍率を、消去のときにかける。
    assert_eq!(table_at("spin_t", 5).spin_points(), base.spin_points());
    assert_eq!(table_at("spin_t", 5).spin_percent(MinoKind::T), 200);
    assert_eq!(table_at("spin_t", 5).spin_percent(MinoKind::S), 100);
}

#[test]
fn 違う種類のスピン強化は_重ねても混ざらない() {
    let mut app = battle_app(1);
    grant_cards(&mut app, &[("spin_t", 2), ("spin_s", 1), ("spin_l", 5)]);
    go(&mut app, AppState::Battle);
    let table = table_of(&mut app);
    for (kind, expected) in [
        (MinoKind::T, 140),
        (MinoKind::S, 120),
        (MinoKind::L, 200),
        (MinoKind::I, 100),
        (MinoKind::O, 100),
        (MinoKind::Z, 100),
        (MinoKind::J, 100),
    ] {
        assert_eq!(table.spin_percent(kind), expected, "{kind:?}");
    }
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
            ("spin_t", 1),
            ("combo_bonus", 2),
            ("b2b_bonus", 3),
            ("perfect_clear_bonus", 5),
        ],
    );
    go(&mut app, AppState::Battle);
    let base = ScoreTable::default();
    let expected = base
        .with_spin_percent(MinoKind::T, 120)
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
    grant_cards(&mut app, &[("spin_t", 3), ("spin_s", 1), ("b2b_bonus", 2)]);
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
    assert_eq!(count::<SpinBonus>(&mut app), 7);
    assert_eq!(count::<ComboBonus>(&mut app), 1);
    assert_eq!(count::<B2bBonus>(&mut app), 1);
    assert_eq!(count::<PerfectClearBonus>(&mut app), 1);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app), ScoreTable::default());
}

#[test]
fn スコア強化カードの定義は_最大レベル5で_1レベルあたり20パーセントで_説明にもそれが出る() {
    let mut app = battle_app(1);
    let world = app.world_mut();
    let limits = world
        .query_filtered::<&Limit, (
            With<Card>,
            Or<(
                With<SpinBonus>,
                With<ComboBonus>,
                With<B2bBonus>,
                With<PerfectClearBonus>,
            )>,
        )>()
        .iter(world)
        .map(|limit| limit.get())
        .collect::<Vec<_>>();
    assert_eq!(limits, [5; 10]);
    let mut percents = world
        .query::<(&SpinBonus, &Caption)>()
        .iter(world)
        .map(|(bonus, caption)| (bonus.percent(), caption.text()))
        .collect::<Vec<_>>();
    percents.extend(
        world
            .query::<(&ComboBonus, &Caption)>()
            .iter(world)
            .map(|(bonus, caption)| (bonus.percent(), caption.text())),
    );
    percents.extend(
        world
            .query::<(&B2bBonus, &Caption)>()
            .iter(world)
            .map(|(bonus, caption)| (bonus.percent(), caption.text())),
    );
    percents.extend(
        world
            .query::<(&PerfectClearBonus, &Caption)>()
            .iter(world)
            .map(|(bonus, caption)| (bonus.percent(), caption.text())),
    );
    assert_eq!(percents.len(), 10);
    for (percent, text) in percents {
        assert_eq!(percent, 20);
        assert!(text.contains(&format!("+{percent}%")), "{text}");
    }
}

#[test]
fn スピン強化の定義は_種類ごとに名前と略号と説明が違い_同じ組に入る() {
    let mut app = battle_app(1);
    let world = app.world_mut();
    let spins = world
        .query::<(&SpinBonus, &Name, &Caption, &Group)>()
        .iter(world)
        .map(|(bonus, name, caption, group)| {
            (
                bonus.kind(),
                name.as_str().to_string(),
                *caption,
                group.name(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(spins.len(), 7);
    for (name, kind) in SPINS {
        let (_, _, caption, group) = spins
            .iter()
            .find(|(other, ..)| *other == kind)
            .expect("種類ごとに1つ");
        assert!(spins.iter().any(|(_, other, ..)| other == name), "{name}");
        assert_eq!(*group, "spin");
        assert!(caption.text().contains("スピンが1レベルごとに +20%"));
    }
    let distinct = |texts: Vec<&str>| texts.iter().collect::<BTreeSet<_>>().len();
    assert_eq!(distinct(spins.iter().map(|s| s.2.name()).collect()), 7);
    assert_eq!(distinct(spins.iter().map(|s| s.2.short()).collect()), 7);
    // スピン以外のスコア強化カード(REN・B2B・PC)は、組を持たない(提示の制限を受けない)。
    let world = app.world_mut();
    let free = world
        .query_filtered::<Has<Group>, (
            With<Card>,
            Or<(With<ComboBonus>, With<B2bBonus>, With<PerfectClearBonus>)>,
        )>()
        .iter(world)
        .collect::<Vec<_>>();
    assert_eq!(free, [false; 3]);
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
fn 勝ったあとのカードの段には_3枚が出て_選ぶと次の戦闘に効く() {
    use crate::fixtures::{frame, tap, win};
    use bevy::input::keyboard::KeyCode;
    use tetrogue::game::card::component::Pick;
    let mut app = battle_app(1);
    win(&mut app, 100);
    assert_eq!(count::<Pick>(&mut app), 3);
    // 選んだカードが 1 レベルになり、次の戦闘の点数表に反映される。
    tap(&mut app, KeyCode::Enter);
    frame(&mut app, 16, &[], &[]);
    assert_ne!(table_of(&mut app), ScoreTable::default());
    assert_eq!(score_of(&mut app).table(), table_of(&mut app));
}

#[test]
fn clear_bonus_はプレイヤーの子を合算して消去スコア倍率を作り直し_定義は数えない() {
    let mut app = battle_app(1);
    let p = player(&mut app);
    // 定義(親を持たない)だけでは既定値(100%)のまま。
    app.world_mut().spawn((Card, ClearBonus::new(40)));
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 100);

    // プレイヤーの子として複数を足すと合算される(100 + 40 + 25 + 25 = 190%)。
    let children = [
        app.world_mut()
            .spawn((Card, ClearBonus::new(40), ChildOf(p)))
            .id(),
        app.world_mut()
            .spawn((Card, ClearBonus::new(25), ChildOf(p)))
            .id(),
        app.world_mut()
            .spawn((Card, ClearBonus::new(25), ChildOf(p)))
            .id(),
    ];
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 190);
    assert_eq!(score_of(&mut app).table().clear_percent(), 190);

    // もう1回戦闘を作り直しても同じ結果(冪等)。
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 190);

    // すべて手放すと既定値(100%)に戻る。
    for child in children {
        app.world_mut().despawn(child);
    }
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 100);
}
