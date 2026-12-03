//! プラグイン全体を、手で進めた時間とキーで動かす。
use super::fixtures::{BOTTOM, board, facing, lock_down_of, mino_at, with_lock_down};
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{
    Direction, LOCK_DOWN_COUNT, LOCK_DOWN_TIME, Mino, MinoKind, MinoState,
};
use crate::adapter_bevy::core::services::BevyCollisionService;
use crate::adapter_bevy::cui_new::CuiPlugin;
use crate::adapter_bevy::cui_new::config::{ControlConfig, HandlingConfig};
use crate::adapter_bevy::cui_new::models::CuiGameOver;
use crate::adapter_bevy::cui_new::systems::{hard_drop_pressed, hold_not_pressed, hold_pressed};
use crate::tetris_core::services::collision::CollisionService;
use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::collections::HashSet;
use std::time::Duration;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, CuiPlugin))
        .init_resource::<ButtonInput<KeyCode>>();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        16,
    )));
    app.update();
    app
}

/// `ms` ミリ秒進めて1回更新する。前の更新のキーを消してから、`pressed` を押し、`released` を離す。
fn frame(app: &mut App, ms: u64, pressed: &[KeyCode], released: &[KeyCode]) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        ms,
    )));
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    input.clear();
    pressed.iter().for_each(|&key| input.press(key));
    released.iter().for_each(|&key| input.release(key));
    app.update();
}

/// 操作中のミノを `mino` に置き換える。
fn put(app: &mut App, mino: Mino) {
    let world = app.world_mut();
    let mut moving = world
        .query::<&mut Mino>()
        .iter_mut(world)
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
        .unwrap();
    *moving = mino;
}

fn put_t(app: &mut App) {
    put(app, mino_at(MinoKind::T, 2, 3));
}

/// 操作中のミノ。
fn mino(app: &mut App) -> Mino {
    *app.world_mut()
        .query::<&Mino>()
        .iter(app.world())
        .find(|mino| matches!(mino.state(), MinoState::Move { .. }))
        .unwrap()
}

/// 接地する位置(最下段)に T を置く。
fn put_grounded_t(app: &mut App) {
    put(app, mino_at(MinoKind::T, BOTTOM - 1, 3));
}

/// 操作中のミノの、ロックダウンの `(回数, タイマー)`。
fn lock_down(app: &mut App) -> (u32, Duration) {
    let (count, timer, _) = lock_down_of(&mino(app));
    (count, timer)
}

/// 盤面にミノが固定されているか。
fn is_locked(app: &mut App) -> bool {
    let world = app.world_mut();
    let board = world.query::<&Board>().single(world).unwrap();
    board
        .rows()
        .iter()
        .flatten()
        .any(|&cell| cell != num_complex::Complex::ZERO)
}

/// 左右のどちらかに1マス動かす更新と、キーを離す更新の1組(合わせて400ms)。
fn shift_once(app: &mut App, key: KeyCode) {
    frame(app, 200, &[key], &[]);
    frame(app, 200, &[], &[key]);
}

fn pos(app: &mut App) -> (i32, i32) {
    let mino = mino(app);
    (mino.index().i, mino.index().j)
}

#[test]
fn das_and_arr_timeline() {
    let mut app = app();
    put_t(&mut app);
    let (row, _) = pos(&mut app);
    frame(&mut app, 16, &[KeyCode::KeyD], &[]);
    let mut actual = vec![pos(&mut app).1];
    for _ in 1..=20 {
        frame(&mut app, 16, &[], &[]);
        actual.push(pos(&mut app).1);
    }
    // DAS(150ms)のあと、ARR(30ms)ごとに1マス動く。右端は j = 7。
    let moves = |t: i32| if t < 150 { 0 } else { (t - 150) / 30 + 1 };
    let expected: Vec<i32> = (0..=20).map(|k| (3 + 1 + moves(16 * k)).min(7)).collect();
    assert_eq!(actual, expected);
    assert_eq!(pos(&mut app).0, row);
}

#[test]
fn soft_drop_is_faster_and_infinite_does_not_lock() {
    // 押さないときと押したときで、30フレーム(480ms)に落ちる行数を比べる。
    let rows = |sdf: f32, key: bool| {
        let mut app = app();
        app.insert_resource(HandlingConfig {
            sdf,
            ..HandlingConfig::load()
        });
        put_t(&mut app);
        let start = pos(&mut app).0;
        frame(&mut app, 16, if key { &[KeyCode::KeyS] } else { &[] }, &[]);
        for _ in 0..29 {
            frame(&mut app, 16, &[], &[]);
        }
        pos(&mut app).0 - start
    };
    let (none, fast, infinite) = (rows(20.0, false), rows(20.0, true), rows(0.0, true));
    assert_eq!(none, 0);
    assert!((8..=11).contains(&fast), "sdf=20 で {fast} 行");
    assert!(infinite >= 17, "sdf=0 で {infinite} 行");
    // sdf=0 は、着地しても猶予(500ms)が過ぎるまで固定されない。
    let mut app = app();
    app.insert_resource(HandlingConfig {
        sdf: 0.0,
        ..HandlingConfig::load()
    });
    put_t(&mut app);
    frame(&mut app, 16, &[KeyCode::KeyS], &[]);
    for _ in 0..20 {
        frame(&mut app, 16, &[], &[]);
    }
    let world = app.world_mut();
    let board = world.query::<&Board>().single(world).unwrap().clone();
    assert!(!BevyCollisionService::check_collide(
        &mino(&mut app),
        &board
    ));
    assert!(
        board
            .rows()
            .iter()
            .flatten()
            .all(|&cell| cell == num_complex::Complex::ZERO)
    );
    // 着地してから500msが過ぎると、固定される。
    frame(&mut app, 200, &[], &[]);
    assert!(is_locked(&mut app));
}

#[test]
fn dcd_pauses_auto_shift_after_hard_drop() {
    let mut app = app();
    app.insert_resource(HandlingConfig {
        dcd_ms: 200,
        ..HandlingConfig::load()
    });
    put_t(&mut app);
    // 右キーを押し続けて DAS が溜まってから、ハードドロップする。
    frame(&mut app, 16, &[KeyCode::KeyD], &[]);
    for _ in 0..12 {
        frame(&mut app, 16, &[], &[]);
    }
    frame(&mut app, 16, &[KeyCode::Space], &[]);
    // 次のミノは中央(j = 3)に出て、DCD の間は動かない。
    assert_eq!(pos(&mut app).1, 3);
    let columns: Vec<i32> = (0..16)
        .map(|_| {
            frame(&mut app, 16, &[], &[]);
            pos(&mut app).1
        })
        .collect();
    assert!(columns[..11].iter().all(|&j| j == 3));
    assert!(columns.iter().any(|&j| j > 3));
}

#[test]
fn random_play_never_panics_and_keeps_invariants() {
    let keys = [
        KeyCode::KeyA,
        KeyCode::KeyD,
        KeyCode::KeyS,
        KeyCode::KeyW,
        KeyCode::Space,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyH,
    ];
    for seed in 0..10u64 {
        let mut state = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut random = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as u32
        };
        let mut app = app();
        let mut down = HashSet::new();
        for step in 0..3000 {
            let (mut pressed, mut released) = (vec![], vec![]);
            for &key in &keys {
                if random() % 8 == 0 {
                    if down.remove(&key) {
                        released.push(key);
                    } else {
                        down.insert(key);
                        pressed.push(key);
                    }
                }
            }
            let ms = [1, 5, 16, 16, 16, 33, 100, 250][(random() % 8) as usize];
            frame(&mut app, ms, &pressed, &released);
            let world = app.world_mut();
            let (board, game_over) = world
                .query::<(&Board, Has<CuiGameOver>)>()
                .single(world)
                .map(|(board, game_over)| (board.clone(), game_over))
                .unwrap();
            let next = world
                .query::<&Mino>()
                .iter(world)
                .filter(|mino| matches!(mino.state(), MinoState::Next { .. }))
                .count();
            assert!(next >= 7, "seed {seed} step {step}");
            if game_over {
                break;
            }
            assert!(
                !BevyCollisionService::check_collide(&mino(&mut app), &board),
                "seed {seed} step {step}: 置けないミノ"
            );
        }
    }
}

#[test]
fn hold_pressed_frame_only_holds() {
    let mut app = app();
    put_t(&mut app);
    let empty = board();
    // ホールドと、回転、ハードドロップを同じ更新で押す。
    frame(
        &mut app,
        16,
        &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW],
        &[],
    );
    let world = app.world_mut();
    let board = world.query::<&Board>().single(world).unwrap().clone();
    let hold = world
        .query::<&Mino>()
        .iter(world)
        .filter(|mino| matches!(mino.state(), MinoState::Hold { .. }))
        .copied()
        .collect::<Vec<_>>();
    assert_eq!(hold.len(), 1);
    assert_eq!(
        (hold[0].kind(), hold[0].state()),
        (MinoKind::T, MinoState::Hold { locked: true })
    );
    // ハードドロップは行われず、新しいミノは回っていない。
    assert_eq!(board, empty);
    assert_eq!(mino(&mut app).direction(), Direction::North);
    // キーを離した次の更新では、ハードドロップができる。
    frame(
        &mut app,
        16,
        &[],
        &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW],
    );
    frame(&mut app, 16, &[KeyCode::KeyW], &[]);
    let world = app.world_mut();
    let board = world.query::<&Board>().single(world).unwrap();
    assert!(*board != empty);
}

#[test]
fn hold_not_pressed_is_false_only_on_the_frame_hold_is_pressed() {
    let mut world = World::new();
    world.insert_resource(ControlConfig::load());
    world.insert_resource(ButtonInput::<KeyCode>::default());
    let run = |world: &mut World| world.run_system_once(hold_not_pressed).unwrap();
    assert!(run(&mut world));
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyK);
    assert!(run(&mut world));
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyH);
    assert!(!run(&mut world));
    // 押し続けているだけの更新では、真になる。
    world.resource_mut::<ButtonInput<KeyCode>>().clear();
    assert!(run(&mut world));
}

#[test]
fn hold_and_hard_drop_pressed_are_true_only_on_the_frame_the_key_is_pressed() {
    let mut world = World::new();
    world.insert_resource(ControlConfig::load());
    world.insert_resource(ButtonInput::<KeyCode>::default());
    assert!(!world.run_system_once(hold_pressed).unwrap());
    assert!(!world.run_system_once(hard_drop_pressed).unwrap());
    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::KeyH);
    keys.press(KeyCode::KeyW);
    assert!(world.run_system_once(hold_pressed).unwrap());
    assert!(world.run_system_once(hard_drop_pressed).unwrap());
    // 押し続けているだけの更新では、偽になる。
    world.resource_mut::<ButtonInput<KeyCode>>().clear();
    assert!(!world.run_system_once(hold_pressed).unwrap());
    assert!(!world.run_system_once(hard_drop_pressed).unwrap());
}

#[test]
fn lock_waits_for_timer_after_landing() {
    let mut app = app();
    put_grounded_t(&mut app);
    // 接地している間は、毎回のフレームでタイマーが進む。
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 240, &[], &[]);
    frame(&mut app, 240, &[], &[]);
    assert!(!is_locked(&mut app));
    // 合計 496ms では、まだ固定されない。
    assert_eq!(
        lock_down(&mut app),
        (LOCK_DOWN_COUNT, Duration::from_millis(4))
    );
    frame(&mut app, 3, &[], &[]);
    assert!(!is_locked(&mut app));
    frame(&mut app, 1, &[], &[]);
    assert!(is_locked(&mut app));
}

#[test]
fn lock_down_does_not_tick_in_the_air() {
    let mut app = app();
    put_t(&mut app);
    for _ in 0..10 {
        frame(&mut app, 16, &[], &[]);
    }
    assert_eq!(lock_down(&mut app), (LOCK_DOWN_COUNT, LOCK_DOWN_TIME));
}

#[test]
fn shifting_on_ground_extends_lock_until_the_sixteenth_reset() {
    let mut app = app();
    put_grounded_t(&mut app);
    frame(&mut app, 16, &[], &[]);
    // 400msごとに動かすと、15回はタイマーが戻って固定されない(合計6000ms)。
    for count in 0..15 {
        let key = if count % 2 == 0 {
            KeyCode::KeyA
        } else {
            KeyCode::KeyD
        };
        shift_once(&mut app, key);
        assert!(!is_locked(&mut app), "{count} 回目");
        // やり直しの回数が減っていく。
        assert_eq!(lock_down(&mut app).0, LOCK_DOWN_COUNT - 1 - count);
    }
    // 回数が残り 1 回(あと1回で 0)。16回目の移動で回数が 0 になり、その更新で固定される。
    assert_eq!(lock_down(&mut app).0, 1);
    frame(&mut app, 200, &[KeyCode::KeyA], &[]);
    assert!(is_locked(&mut app));
}

#[test]
fn rotating_on_ground_extends_lock_until_the_sixteenth_reset() {
    let mut app = app();
    // 東向きの T は、最下段で接地している(縦に3マス)。回転すると、接地したまま向きが変わる。
    put(
        &mut app,
        facing(MinoKind::T, BOTTOM - 2, 3, Direction::East),
    );
    frame(&mut app, 16, &[], &[]);
    for count in 0..15 {
        let key = if count % 2 == 0 {
            KeyCode::KeyK
        } else {
            KeyCode::KeyJ
        };
        frame(&mut app, 200, &[key], &[]);
        frame(&mut app, 200, &[], &[key]);
        assert!(!is_locked(&mut app), "{count} 回目");
        assert_eq!(lock_down(&mut app).0, LOCK_DOWN_COUNT - 1 - count);
    }
    frame(&mut app, 16, &[KeyCode::KeyK], &[]);
    assert!(is_locked(&mut app));
}

#[test]
fn falling_to_a_lower_row_does_not_restore_resets() {
    // 回数が残り 1 のミノを空中から落として着地させても、回数は戻らない(core の規則)。
    let mut app = app();
    put(
        &mut app,
        with_lock_down(mino_at(MinoKind::T, BOTTOM - 4, 3), 1, LOCK_DOWN_TIME),
    );
    while pos(&mut app).0 < BOTTOM - 1 {
        frame(&mut app, 100, &[], &[]);
    }
    assert!(!is_locked(&mut app));
    assert_eq!(
        lock_down(&mut app),
        (1, LOCK_DOWN_TIME - Duration::from_millis(100))
    );
}

#[test]
fn hard_drop_locks_without_delay() {
    let mut app = app();
    put_t(&mut app);
    frame(&mut app, 16, &[KeyCode::Space], &[]);
    assert!(is_locked(&mut app));
}
