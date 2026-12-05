use crate::fixtures::{
    BOTTOM, app, assert_mino_invariants, battle_app_with_relics, count, frame, grounded_t, mino,
    moving, next_count, put, remove_moving, set_lock_down, wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::core::adapter::Active;
use tetrogue::game::core::models::mino::{Direction, LockDownState, Mino, MinoKind};
use tetrogue::game::mino::component::LockDownRule;
use tetrogue::game::next::component::{NEXT_LEN, NextCount, Queued, SevenBag};
use tetrogue::game::shared::component::Player;

fn counts(app: &mut App) -> Vec<u32> {
    let world = app.world_mut();
    let mut counts = world
        .query::<&Queued>()
        .iter(world)
        .map(Queued::count)
        .collect::<Vec<_>>();
    counts.sort();
    counts
}

#[test]
fn 起動後に待ち行列が補充され_操作中のミノが1つ出る() {
    let mut app = app();
    assert!(next_count(&mut app) >= NEXT_LEN - 1);
    assert_eq!(count::<Active>(&mut app), 1);
    assert_mino_invariants(&mut app);
}

#[test]
fn 待ち行列は固定のあとも_next_len_以上に保たれ_カウントは続く() {
    let mut app = app();
    (0..10).for_each(|_| {
        put(&mut app, grounded_t());
        frame(&mut app, 16, &[], &[]);
        frame(&mut app, 16, &[KeyCode::KeyW], &[KeyCode::KeyW]);
        // 揃わない固定を続けて盤面を使い果たさないよう、毎回、盤面を空に戻す。
        crate::fixtures::set_board(&mut app, crate::fixtures::empty_board());
    });
    let counts = counts(&mut app);
    assert!(counts.len() >= NEXT_LEN - 1);
    assert_eq!(counts, (0..counts.len() as u32).collect::<Vec<_>>());
    assert_mino_invariants(&mut app);
}

#[test]
fn 出現位置は盤面の幅の中央() {
    let mut app = app();
    let spawned = moving(&mut app);
    assert_eq!(
        spawned.index(),
        spawned
            .kind()
            .spawn_index(&crate::fixtures::board_of(&mut app))
    );
    assert_eq!(spawned.direction(), Direction::North);
}

#[test]
fn 基準のルールの出現は回数_1_猶予_500ms() {
    let mut app = app();
    assert_eq!(
        moving(&mut app).lock_down(),
        LockDownState::new(
            1,
            Duration::from_millis(500),
            Duration::from_millis(500),
            None,
            19,
            1,
        )
    );
}

#[test]
fn lock_down_の値を変えると次に出るミノの回数と猶予が変わる() {
    let mut app = app();
    set_lock_down(&mut app, LockDownRule::new(3, Duration::from_millis(500)));
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    // 回数 0 の T が固定され、次のミノが、設定の値(timer を lock_time で始める)で出る。
    assert_eq!(
        moving(&mut app).lock_down(),
        LockDownState::new(
            3,
            Duration::from_millis(500),
            Duration::from_millis(500),
            None,
            19,
            3,
        )
    );
}

#[test]
fn 出たミノが接地していても_猶予のぶん固定が遅れる() {
    let mut app = app();
    set_lock_down(&mut app, LockDownRule::new(3, Duration::from_millis(500)));
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    // 次のミノを、接地した位置に動かして、猶予が尽きるまで固定されないことを確かめる。
    let spawned = moving(&mut app);
    // 先に固定した T と重ならない列に置く。
    let index = mino(MinoKind::O, BOTTOM - 1, 7, Direction::North).index();
    put(
        &mut app,
        Mino::new(MinoKind::O, index, Direction::North, spawned.lock_down()),
    );
    wait(&mut app, 400);
    assert!(crate::fixtures::locked(&mut app).is_empty());
    wait(&mut app, 200);
    assert_eq!(crate::fixtures::locked(&mut app).len(), 1);
}

#[test]
fn 先頭がない待ち行列からは出現させず_残りの順番も詰めない() {
    let mut app = app();
    remove_moving(&mut app);
    let head = {
        let world = app.world_mut();
        world
            .query::<(Entity, &Queued)>()
            .iter(world)
            .find(|(_, queued)| queued.count() == 0)
            .map(|(entity, _)| entity)
            .unwrap()
    };
    app.world_mut().despawn(head);
    // 先頭(0)を消した状態で、残りの先頭は 1 以上。補充されても 0 は増えないので出現せず、1 も 0 に詰められない。
    let before = counts(&mut app);
    assert!(!before.contains(&0));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(count::<Active>(&mut app), 0);
    let after = counts(&mut app);
    assert!(!after.contains(&0));
    assert!(before.iter().all(|c| after.contains(c)));
}

#[test]
fn 表示数の_component_は古典ルールで_0() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(
        world
            .query_filtered::<&NextCount, With<Player>>()
            .single(world)
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn プレイヤーに_next_の表示数0が付く() {
    let mut app = app();
    let world = app.world_mut();
    let next_count = world
        .query_filtered::<&NextCount, With<Player>>()
        .single(world)
        .unwrap();
    assert_eq!(next_count.count(), 0);
}

/// 操作中のミノと、待ち行列(`Queued`)のミノを順番に並べた種類。
fn sequence(app: &mut App) -> Vec<MinoKind> {
    let world = app.world_mut();
    let mut minos = world
        .query_filtered::<&MinoKind, With<Active>>()
        .iter(world)
        .map(|&kind| (0, kind))
        .collect::<Vec<_>>();
    minos.extend(
        world
            .query::<(&MinoKind, &Queued)>()
            .iter(world)
            .map(|(&kind, queued)| (queued.count() + 1, kind)),
    );
    minos.sort_by_key(|(order, _)| *order);
    minos.into_iter().map(|(_, kind)| kind).collect()
}

#[test]
fn 供給のルールは_印がなければ完全ランダム() {
    let mut first = app();
    let world = first.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), (With<Player>, With<SevenBag>)>()
            .iter(world)
            .count(),
        0
    );
    // 完全ランダムなら、最初の7個が全種になるとは限らない(全種になる確率は 0.6% 程度なので、40回のどこかで崩れる)。
    let broken = (0..40).any(|_| {
        let mut app = app();
        frame(&mut app, 16, &[], &[]);
        let kinds = sequence(&mut app);
        kinds
            .as_chunks::<7>()
            .0
            .iter()
            .any(|bag| !MinoKind::ALL.iter().all(|kind| bag.contains(kind)))
    });
    assert!(broken);
}

#[test]
fn 供給のルールが7種1巡なら_最初から7個ごとに全種がそろう() {
    for _ in 0..20 {
        let mut app = battle_app_with_relics(&[("seven_bag", 1)]);
        frame(&mut app, 16, &[], &[]);
        let kinds = sequence(&mut app);
        assert!(kinds.len() >= 13);
        for bag in kinds.as_chunks::<7>().0.iter() {
            assert!(
                MinoKind::ALL.iter().all(|kind| bag.contains(kind)),
                "{bag:?}"
            );
        }
    }
}

#[test]
fn 七種一巡の印があれば_待ち行列の最初の7個は7種そろう() {
    for _ in 0..20 {
        let mut app = battle_app_with_relics(&[("seven_bag", 1)]);
        frame(&mut app, 16, &[], &[]);
        let kinds = sequence(&mut app);
        assert!(
            MinoKind::ALL.iter().all(|kind| kinds[..7].contains(kind)),
            "{kinds:?}"
        );
    }
}

#[test]
fn 七種一巡のルールは出して補充しても袋が続く() {
    let mut app = battle_app_with_relics(&[("seven_bag", 1)]);
    // 固定して次のミノを出すのを、14回繰り返し、出た順を集める。
    let spawned = (0..14)
        .map(|_| {
            frame(&mut app, 16, &[], &[]);
            let kind = moving(&mut app).kind();
            remove_moving(&mut app);
            kind
        })
        .collect::<Vec<_>>();
    for bag in spawned.as_chunks::<7>().0.iter() {
        assert!(
            MinoKind::ALL.iter().all(|kind| bag.contains(kind)),
            "{bag:?}"
        );
    }
}
