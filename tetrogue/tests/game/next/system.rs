use crate::fixtures::{
    BOTTOM, app, frame, grounded_t, mino, moving, next_count, put, set_lock_down, wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::core::models::mino::{Direction, Mino, MinoKind, MinoState};
use tetrogue::game::core::services::spawn::random::NEXT_LEN;
use tetrogue::game::mino::component::LockDown;
use tetrogue::game::next::component::NextVisible;

fn counts(app: &mut App) -> Vec<u32> {
    let world = app.world_mut();
    let mut counts = world
        .query::<&Mino>()
        .iter(world)
        .filter_map(|mino| match mino.state() {
            MinoState::Next { count } => Some(count),
            _ => None,
        })
        .collect::<Vec<_>>();
    counts.sort();
    counts
}

#[test]
fn 起動後に待ち行列が補充され_操作中のミノが1つ出る() {
    let mut app = app();
    assert!(next_count(&mut app) >= NEXT_LEN - 1);
    let world = app.world_mut();
    let moving_count = world
        .query::<&Mino>()
        .iter(world)
        .filter(|mino| matches!(mino.state(), MinoState::Move { .. }))
        .count();
    assert_eq!(moving_count, 1);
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
fn 古典ルールの出現は回数_0_猶予_0() {
    let mut app = app();
    assert_eq!(
        moving(&mut app).state(),
        MinoState::Move {
            count: 0,
            timer: Duration::ZERO,
            lock_time: Duration::ZERO,
            last_rotation: None,
        }
    );
}

#[test]
fn lock_down_の値を変えると次に出るミノの回数と猶予が変わる() {
    let mut app = app();
    set_lock_down(&mut app, LockDown::new(3, Duration::from_millis(500)));
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    // 回数 0 の T が固定され、次のミノが、設定の値(timer を lock_time で始める)で出る。
    assert_eq!(
        moving(&mut app).state(),
        MinoState::Move {
            count: 3,
            timer: Duration::from_millis(500),
            lock_time: Duration::from_millis(500),
            last_rotation: None,
        }
    );
}

#[test]
fn 出たミノが接地していても_猶予のぶん固定が遅れる() {
    let mut app = app();
    set_lock_down(&mut app, LockDown::new(3, Duration::from_millis(500)));
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    // 次のミノを、接地した位置に動かして、猶予が尽きるまで固定されないことを確かめる。
    let spawned = moving(&mut app);
    // 先に固定した T と重ならない列に置く。
    let index = mino(MinoKind::O, BOTTOM - 1, 7, Direction::North).index();
    put(
        &mut app,
        Mino::new(MinoKind::O, index, Direction::North, spawned.state()),
    );
    wait(&mut app, 400);
    assert!(crate::fixtures::locked(&mut app).is_empty());
    wait(&mut app, 200);
    assert_eq!(crate::fixtures::locked(&mut app).len(), 1);
}

#[test]
fn 表示数の_component_は古典ルールで_0() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(
        world.query::<&NextVisible>().single(world).unwrap().count(),
        0
    );
}

#[test]
fn プレイヤーに_next_の表示数0が付く() {
    let mut app = app();
    let world = app.world_mut();
    let next_visible = world.query::<&NextVisible>().single(world).unwrap();
    assert_eq!(next_visible.count(), 0);
}
