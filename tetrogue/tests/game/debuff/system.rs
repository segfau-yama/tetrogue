use crate::fixtures::{
    battle_app, block, clear_debuffs, count, drop_relics, edited, empty_board, frame, go,
    grant_all, is_defeated, lose_run, remove_moving, set_board, set_run, state_of, title_app, wait,
    win_and_skip,
};
use bevy::ecs::relationship::RelationshipTarget;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use std::collections::BTreeSet;
use tetrogue::game::debuff::component::DebuffBanner;
use tetrogue::game::debuff::system::{ApplyDebuff, debuff_select_system};
use tetrogue::game::run::component::Run;
use tetrogue::game::shared::component::{ActiveDebuff, Caption, Debuff, InstanceOf, Instances};
use tetrogue::game::shared::schedule::AppState;

/// テスト用のダミー効果 Component(`Clone` を持つ)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct DummyEffect(u32);

/// テスト用のダミーのデバフ定義を作る。
fn spawn_dummy_debuff(
    app: &mut App,
    key: &'static str,
    name: &'static str,
    text: &'static str,
    effect: u32,
) -> Entity {
    app.world_mut()
        .spawn((
            Debuff,
            DummyEffect(effect),
            Caption::new(name, "", text),
            Name::new(key),
        ))
        .id()
}

/// 定義を積んだうえで `floor` 階の戦闘へ進める。
fn battle_at_floor(app: &mut App, floor: u32) {
    go(app, AppState::Battle);
    if floor > 1 {
        set_run(app, (1..floor).fold(Run::default(), |run, _| run.won(0, 0)));
        go(app, AppState::Battle);
    }
}

#[test]
fn 通常階の戦闘では_active_debuff_が作られない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    spawn_dummy_debuff(&mut app, "dummy", "ダミー", "テスト用の説明", 7);

    battle_at_floor(&mut app, 1);
    assert_eq!(count::<ActiveDebuff>(&mut app), 0);
    assert_eq!(count::<DebuffBanner>(&mut app), 0);

    // 9階(ボス直前の通常階)でも発動しない。
    set_run(
        &mut app,
        (1..9).fold(Run::default(), |run, _| run.won(0, 0)),
    );
    go(&mut app, AppState::Battle);
    assert_eq!(count::<ActiveDebuff>(&mut app), 0);
}

#[test]
fn ボス階に入ると_active_debuff_が1つ作られ_効果だけ複製されて定義に紐づく() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    let definition = spawn_dummy_debuff(&mut app, "dummy", "ダミー", "テスト用の説明", 42);

    battle_at_floor(&mut app, 10);

    assert_eq!(count::<ActiveDebuff>(&mut app), 1);

    let world = app.world_mut();
    let (active_entity, instance_of, effect) = world
        .query_filtered::<(Entity, &InstanceOf, &DummyEffect), With<ActiveDebuff>>()
        .single(world)
        .expect("発動中のデバフが1つある");

    assert_ne!(active_entity, definition);
    assert_eq!(instance_of.definition(), definition);
    assert_eq!(*effect, DummyEffect(42));

    let entity_ref = world.entity(active_entity);
    assert!(entity_ref.contains::<Debuff>());
    assert!(!entity_ref.contains::<Caption>());
    assert!(!entity_ref.contains::<Name>());
    assert!(!entity_ref.contains::<Instances>());

    let instances = world
        .entity(definition)
        .get::<Instances>()
        .expect("定義側に Instances が付く");
    assert_eq!(instances.len(), 1);
    assert_eq!(instances.iter().next(), Some(active_entity));
}

#[test]
fn 定義が0個のときは_ボス階でも発動せずパニックしない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    battle_at_floor(&mut app, 10);
    assert_eq!(count::<ActiveDebuff>(&mut app), 0);
    assert_eq!(count::<DebuffBanner>(&mut app), 0);
}

#[test]
fn 複数定義があるとき_ボス戦でちょうど1つが選ばれる() {
    let mut picked = BTreeSet::new();
    for _ in 0..32 {
        let mut app = title_app();
        clear_debuffs(&mut app);
        spawn_dummy_debuff(&mut app, "beta", "ベータ", "説明B", 2);
        spawn_dummy_debuff(&mut app, "alpha", "アルファ", "説明A", 1);

        battle_at_floor(&mut app, 10);

        assert_eq!(count::<ActiveDebuff>(&mut app), 1);
        let world = app.world_mut();
        let effect = *world
            .query_filtered::<&DummyEffect, With<ActiveDebuff>>()
            .single(world)
            .unwrap();
        assert!(matches!(effect, DummyEffect(1) | DummyEffect(2)));
        picked.insert(effect.0);
    }
    // ランダム選出なので十分な回数で両方が出る(定義のどれか1つが選ばれることの確認)。
    assert_eq!(picked, BTreeSet::from([1, 2]));
}

#[test]
fn すでに_active_debuff_がある状態で_build_相当を再度流しても重複しない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    spawn_dummy_debuff(&mut app, "dummy", "ダミー", "テスト用の説明", 10);
    battle_at_floor(&mut app, 10);

    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
    let first = {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<ActiveDebuff>>()
            .single(world)
            .unwrap()
    };

    // EnterSet::Build 相当をもう1回流す。
    app.world_mut()
        .run_system_once(debuff_select_system)
        .expect("debuff_select_system が走る");
    app.world_mut().flush();

    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
    let after = {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<ActiveDebuff>>()
            .single(world)
            .unwrap()
    };
    assert_eq!(after, first);
}

#[test]
fn 戦闘を出ると_active_debuff_と表示が消え_次の通常階には残らない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    let definition = spawn_dummy_debuff(&mut app, "dummy", "ダミー", "テスト用の説明", 5);
    battle_at_floor(&mut app, 10);
    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
    assert_eq!(count::<DebuffBanner>(&mut app), 1);

    // 獲得画面へ出ると消える。
    go(&mut app, AppState::Reward);
    assert_eq!(state_of(&app), AppState::Reward);
    assert_eq!(count::<ActiveDebuff>(&mut app), 0);
    assert_eq!(count::<DebuffBanner>(&mut app), 0);
    assert!(app.world().entity(definition).get::<Instances>().is_none());

    // 10階のボスに勝って11階(通常階)へ進んでも残らない。
    go(&mut app, AppState::Battle);
    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
    win_and_skip(&mut app, 100);
    assert_eq!(state_of(&app), AppState::Battle);
    assert_eq!(count::<ActiveDebuff>(&mut app), 0);
    assert_eq!(count::<DebuffBanner>(&mut app), 0);
}

#[test]
fn 敗北してラン終了へ出ても_active_debuff_と表示が消える() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    let definition = spawn_dummy_debuff(&mut app, "dummy", "ダミー", "テスト用の説明", 5);
    battle_at_floor(&mut app, 10);
    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
    assert_eq!(count::<DebuffBanner>(&mut app), 1);

    lose_run(&mut app);
    assert_eq!(state_of(&app), AppState::RunEnd);
    assert_eq!(count::<ActiveDebuff>(&mut app), 0);
    assert_eq!(count::<DebuffBanner>(&mut app), 0);
    assert!(app.world().entity(definition).get::<Instances>().is_none());
}

#[test]
fn apply_debuff_は定義以外には何もしない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    let definition = spawn_dummy_debuff(&mut app, "dummy", "ダミー", "テスト用の説明", 3);
    // Debuff を持たない Entity。
    let plain = app
        .world_mut()
        .spawn((DummyEffect(99), Name::new("plain")))
        .id();

    app.world_mut().commands().entity(plain).queue(ApplyDebuff);
    app.world_mut().flush();
    assert_eq!(count::<ActiveDebuff>(&mut app), 0);

    // 定義には適用できる。
    app.world_mut()
        .commands()
        .entity(definition)
        .queue(ApplyDebuff);
    app.world_mut().flush();
    assert_eq!(count::<ActiveDebuff>(&mut app), 1);

    // すでに ActiveDebuff を持つ Entity に再度適用しても複製しない。
    let active = {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<ActiveDebuff>>()
            .single(world)
            .unwrap()
    };
    app.world_mut().commands().entity(active).queue(ApplyDebuff);
    app.world_mut().flush();
    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
}

#[test]
fn レリックを捨てても_発動中のデバフは巻き込まれない() {
    let mut app = title_app();
    clear_debuffs(&mut app);
    spawn_dummy_debuff(&mut app, "dummy", "ダミー", "テスト用の説明", 1);
    battle_at_floor(&mut app, 10);
    grant_all(&mut app, &[("srs", 1)]);

    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
    drop_relics(&mut app);
    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
}

#[test]
fn 全5種のデバフ定義がそろっていて_名前が重複しない() {
    let mut app = title_app();
    let world = app.world_mut();
    let definitions = world
        .query_filtered::<(&Name, &Caption), (With<Debuff>, Without<ActiveDebuff>)>()
        .iter(world)
        .map(|(name, caption)| {
            assert!(!caption.name().is_empty());
            assert!(!caption.text().is_empty());
            name.as_str().to_string()
        })
        .collect::<Vec<_>>();
    let unique = definitions.iter().cloned().collect::<BTreeSet<_>>();
    assert_eq!(definitions.len(), 5);
    assert_eq!(
        unique,
        BTreeSet::from([
            "blind_board".to_string(),
            "block_hold".to_string(),
            "fast_fall".to_string(),
            "hide_next".to_string(),
            "no_rotate_ccw".to_string(),
        ])
    );
}

#[test]
fn ボス戦では全5種からランダムに1つ選ばれ_ミス復活でも維持され_戦闘終了で消える() {
    let mut picked = BTreeSet::new();
    for _ in 0..80 {
        let mut app = battle_app(10);
        assert_eq!(count::<ActiveDebuff>(&mut app), 1);
        assert_eq!(count::<DebuffBanner>(&mut app), 1);
        let world = app.world_mut();
        let definition = world
            .query_filtered::<&InstanceOf, With<ActiveDebuff>>()
            .single(world)
            .unwrap()
            .definition();
        let name = world.entity(definition).get::<Name>().unwrap().as_str();
        picked.insert(name.to_string());
    }
    assert_eq!(
        picked,
        BTreeSet::from([
            "blind_board".to_string(),
            "block_hold".to_string(),
            "fast_fall".to_string(),
            "hide_next".to_string(),
            "no_rotate_ccw".to_string(),
        ])
    );

    // ミスしてもライフが残っていれば復活後に同じデバフが維持され、勝って戦闘を出ると消える。
    let mut app = battle_app(10);
    let (active_before, def_before) = {
        let world = app.world_mut();
        let (entity, instance_of) = world
            .query_filtered::<(Entity, &InstanceOf), With<ActiveDebuff>>()
            .single(world)
            .unwrap();
        (entity, instance_of.definition())
    };
    set_board(
        &mut app,
        edited(&empty_board(), |i, j, cell| {
            if (19..=20).contains(&i) && (3..=5).contains(&j) {
                block()
            } else {
                cell
            }
        }),
    );
    remove_moving(&mut app);
    frame(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
    wait(&mut app, 1600);
    assert!(!is_defeated(&mut app));
    assert_eq!(count::<ActiveDebuff>(&mut app), 1);
    assert_eq!(count::<DebuffBanner>(&mut app), 1);
    let (active_after, def_after) = {
        let world = app.world_mut();
        let (entity, instance_of) = world
            .query_filtered::<(Entity, &InstanceOf), With<ActiveDebuff>>()
            .single(world)
            .unwrap();
        (entity, instance_of.definition())
    };
    assert_eq!(active_after, active_before);
    assert_eq!(def_after, def_before);

    win_and_skip(&mut app, 100);
    assert_eq!(count::<ActiveDebuff>(&mut app), 0);
    assert_eq!(count::<DebuffBanner>(&mut app), 0);
}
