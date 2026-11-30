//! プラグイン全体を、手で進めた時間とキーで動かす。
use crate::adapter_bevy::core::models::board::{Board, Cell};
use crate::adapter_bevy::core::models::hold::Hold;
use crate::adapter_bevy::core::models::mino::{Direction, Index, Mino, MinoKind};
use crate::adapter_bevy::cui_new::CuiPlugin;
use crate::adapter_bevy::cui_new::config::{ControlConfig, HandlingConfig};
use crate::adapter_bevy::cui_new::models::{
    CuiBoard, CuiGameOver, CuiHold, CuiLockDown, CuiMino, CuiNext,
};
use crate::adapter_bevy::cui_new::services::CuiServices;
use crate::adapter_bevy::cui_new::systems::{hard_drop_pressed, hold_not_pressed, hold_pressed};
use crate::tetris_core::services::placement::PlacementService;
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

fn put_t(app: &mut App) {
    let world = app.world_mut();
    let mut mino = world.query::<&mut CuiMino>().single_mut(world).unwrap();
    mino.0 = Mino::new(MinoKind::T, Index { i: 2, j: 3 });
}

fn mino(app: &mut App) -> Mino {
    app.world_mut()
        .query::<&CuiMino>()
        .single(app.world())
        .unwrap()
        .0
}

/// 接地する位置(最下段)に T を置く。
fn put_grounded_t(app: &mut App) {
    let world = app.world_mut();
    let mut mino = world.query::<&mut CuiMino>().single_mut(world).unwrap();
    mino.0 = Mino::new(MinoKind::T, Index { i: 20, j: 3 });
}

/// 盤面にミノが固定されているか。
fn is_locked(app: &mut App) -> bool {
    let world = app.world_mut();
    let board = world.query::<&CuiBoard>().single(world).unwrap();
    board
        .0
        .cells
        .iter()
        .flatten()
        .any(|&cell| cell != Cell::Empty)
}

/// 左右のどちらかに1マス動かす更新と、キーを離す更新の1組(合わせて400ms)。
fn shift_once(app: &mut App, key: KeyCode) {
    frame(app, 200, &[key], &[]);
    frame(app, 200, &[], &[key]);
}

fn pos(app: &mut App) -> (i32, i32) {
    let mino = mino(app);
    (mino.index.i, mino.index.j)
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
    let (board, mino) = world
        .query::<(&CuiBoard, &CuiMino)>()
        .single(world)
        .unwrap();
    assert!(CuiServices::is_valid(board, mino));
    assert!(
        board
            .0
            .cells
            .iter()
            .flatten()
            .all(|&cell| cell == Cell::Empty)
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
            let (board, mino, next, game_over) = world
                .query::<(&CuiBoard, &CuiMino, &CuiNext, Has<CuiGameOver>)>()
                .single(world)
                .unwrap();
            assert!(next.0.0.len() >= 7, "seed {seed} step {step}");
            if game_over {
                break;
            }
            assert!(
                CuiServices::is_valid(board, mino),
                "seed {seed} step {step}: 置けないミノ"
            );
        }
    }
}

#[test]
fn hold_pressed_frame_only_holds() {
    let mut app = app();
    put_t(&mut app);
    let empty = Board::new(10, 20, 2);
    // ホールドと、回転、ハードドロップを同じ更新で押す。
    frame(
        &mut app,
        16,
        &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW],
        &[],
    );
    let world = app.world_mut();
    let (board, mino, hold) = world
        .query::<(&CuiBoard, &CuiMino, &CuiHold)>()
        .single(world)
        .unwrap();
    assert_eq!(
        hold.0,
        Hold {
            kind: Some(MinoKind::T),
            used: true
        }
    );
    // ハードドロップは行われず、新しいミノは回っていない。
    assert_eq!(board.0, empty);
    assert_eq!(mino.0.direction, Direction::North);
    // キーを離した次の更新では、ハードドロップができる。
    frame(
        &mut app,
        16,
        &[],
        &[KeyCode::KeyH, KeyCode::KeyK, KeyCode::KeyW],
    );
    frame(&mut app, 16, &[KeyCode::KeyW], &[]);
    let world = app.world_mut();
    let board = world.query::<&CuiBoard>().single(world).unwrap();
    assert!(board.0 != empty);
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
fn lock_waits_for_delay_after_landing() {
    let mut app = app();
    put_grounded_t(&mut app);
    // 接地した更新でタイマーが始まる。
    frame(&mut app, 16, &[], &[]);
    frame(&mut app, 240, &[], &[]);
    frame(&mut app, 240, &[], &[]);
    assert!(!is_locked(&mut app));
    // 合計499msでは、まだ固定されない。
    frame(&mut app, 19, &[], &[]);
    assert!(!is_locked(&mut app));
    frame(&mut app, 1, &[], &[]);
    assert!(is_locked(&mut app));
}

#[test]
fn shifting_on_ground_extends_lock_until_resets_run_out() {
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
    }
    // 回数を使い切ったので、16回目の移動ではタイマーが戻らず、次の満了で固定される。
    frame(&mut app, 200, &[KeyCode::KeyA], &[]);
    assert!(is_locked(&mut app));
}

#[test]
fn falling_to_new_lowest_row_restores_resets() {
    let mut app = app();
    put_grounded_t(&mut app);
    frame(&mut app, 16, &[], &[]);
    for count in 0..15 {
        let key = if count % 2 == 0 {
            KeyCode::KeyA
        } else {
            KeyCode::KeyD
        };
        shift_once(&mut app, key);
    }
    assert!(!is_locked(&mut app));
    // 空中に戻して、重力で落とす。最も低い行は、まだ最下段ではない。
    let world = app.world_mut();
    let mut mino = world.query::<&mut CuiMino>().single_mut(world).unwrap();
    mino.0 = Mino::new(MinoKind::T, Index { i: 18, j: 3 });
    while pos(&mut app).0 < 20 {
        frame(&mut app, 100, &[], &[]);
    }
    // 新しい最下段に着地した更新では、回数が上限に戻り、タイマーが始まる。
    let lock_down = *app
        .world_mut()
        .query::<&CuiLockDown>()
        .single(app.world())
        .unwrap();
    assert_eq!(lock_down, CuiLockDown::new(21, 15).moved(true));
    assert!(!is_locked(&mut app));
}

#[test]
fn hard_drop_locks_without_delay() {
    let mut app = app();
    put_t(&mut app);
    frame(&mut app, 16, &[KeyCode::Space], &[]);
    assert!(is_locked(&mut app));
}
