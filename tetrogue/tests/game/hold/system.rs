use crate::fixtures::{
    app, battle_app_with, battle_app_with_relics, block, board_of, cells, edited, empty_board,
    frame, frame_held, grounded_t, held, is_defeated, locked, mino, mino_where, moving, put,
    set_board, tap, wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::hold::component::{Hold, HoldPanel};
use tetrogue::game::mino::component::GravityInterval;
use tetrogue::game::shared::component::Player;
use tetrogue::game::shared::config::HandlingConfig;

/// ホールドできるルールの、1階の戦闘中のアプリ。
pub fn hold_app() -> App {
    battle_app_with_relics(&[("hold", 1)])
}

#[test]
fn ホールドできないルールでは_キーを押しても何も起きない() {
    let mut app = app();
    let before = moving(&mut app);
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::ShiftLeft);
    assert_eq!(held(&mut app), None);
    assert_eq!(moving(&mut app).kind(), before.kind());
}

#[test]
fn ホールドの印がなければ_枠もない_印があれば_枠が作られる() {
    let mut app = app();
    let world = app.world_mut();
    let on_player = |world: &mut World| {
        world
            .query_filtered::<(), (With<Player>, With<Hold>)>()
            .iter(world)
            .count()
    };
    assert_eq!(on_player(world), 0);
    assert_eq!(world.query::<&HoldPanel>().iter(world).count(), 0);
    let mut app = hold_app();
    let world = app.world_mut();
    assert_eq!(on_player(world), 1);
    assert_eq!(world.query::<&HoldPanel>().iter(world).count(), 1);
}

#[test]
fn 初回のホールドで操作中のミノが_hold_になり_次のミノが出る() {
    let mut app = hold_app();
    let first = moving(&mut app);
    let next_head = mino_where(&mut app, |state| state == MinoState::Next { count: 0 });
    tap(&mut app, KeyCode::KeyC);
    let held = held(&mut app).expect("ホールドされた");
    assert_eq!(held.kind(), first.kind());
    assert_eq!(held.state(), MinoState::Hold { locked: true });
    // 次のミノが、そのまま操作中になる。
    assert_eq!(moving(&mut app).kind(), next_head.kind());
}

#[test]
fn 左シフトでもホールドできる() {
    let mut app = hold_app();
    tap(&mut app, KeyCode::ShiftLeft);
    assert!(held(&mut app).is_some());
}

#[test]
fn 固定するまで_2回目のホールドは効かない() {
    let mut app = hold_app();
    tap(&mut app, KeyCode::KeyC);
    let after_first = moving(&mut app);
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(moving(&mut app), after_first);
    assert_eq!(
        held(&mut app).unwrap().state(),
        MinoState::Hold { locked: true }
    );
}

#[test]
fn 固定するとロックが解除され_入れ替えられる() {
    let mut app = hold_app();
    let first = moving(&mut app);
    tap(&mut app, KeyCode::KeyC);
    // ハードドロップで固定する。
    tap(&mut app, KeyCode::Space);
    assert_eq!(
        held(&mut app).unwrap().state(),
        MinoState::Hold { locked: false }
    );
    let before_swap = moving(&mut app);
    tap(&mut app, KeyCode::KeyC);
    // 入れ替わって、最初のミノが出現位置で操作中になる。
    let swapped = moving(&mut app);
    assert_eq!(swapped.kind(), first.kind());
    assert_eq!(
        swapped.index(),
        first
            .kind()
            .spawn_index(&crate::fixtures::board_of(&mut app))
    );
    let now_held = held(&mut app).unwrap();
    assert_eq!(now_held.kind(), before_swap.kind());
    assert_eq!(now_held.state(), MinoState::Hold { locked: true });
}

#[test]
fn ホールドから出たミノにも_ロックダウンの値が効く() {
    // ロックダウンを2つ重ねた値(機会 4 回、猶予 500ms)。
    let mut app = battle_app_with_relics(&[("hold", 1), ("lock_down", 2)]);
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(
        moving(&mut app).state(),
        MinoState::Move {
            count: 4,
            timer: Duration::from_millis(500),
            lock_time: Duration::from_millis(500),
            last_rotation: None,
            lowest: 19,
            count_max: 4,
        }
    );
}

/// `kind` の出現位置(盤面から決まる)をふさいだ盤面。
fn spawn_blocked(app: &mut App, kind: MinoKind) -> Board {
    let index = kind.spawn_index(&board_of(app));
    let spawn_cells = cells(&mino(kind, index.i, index.j, Direction::North));
    edited(&empty_board(), |i, j, cell| {
        if spawn_cells.contains(&(i, j)) {
            block()
        } else {
            cell
        }
    })
}

/// ホールドの入れ替えが、出現位置のふさがりで置けない状態にする。
/// ホールド中のミノを作ってから、操作中のミノを `put` で出現位置から離し、ホールド中のミノの出現位置をふさぐ。
/// 空フレームで未敗北を確かめ、残りの `Locked` を空にする。戻り値は、(入れ替えで出るミノの種類, いま操作中のミノの種類)。
fn blocked_swap_app() -> (App, MinoKind, MinoKind) {
    let mut app = hold_app();
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    let coming = held(&mut app).unwrap().kind();
    let going = moving(&mut app).kind();
    put(&mut app, mino(going, 10, 3, Direction::North));
    let blocked = spawn_blocked(&mut app, coming);
    set_board(&mut app, blocked);
    frame_held(&mut app, 16, &[], &[]);
    assert!(!is_defeated(&mut app), "入れ替える前は敗北していない");
    locked(&mut app);
    (app, coming, going)
}

#[test]
fn ホールドから出たミノが置けなければ敗北する() {
    let (mut app, coming, going) = blocked_swap_app();
    frame_held(&mut app, 16, &[KeyCode::KeyC], &[]);
    assert!(is_defeated(&mut app));
    assert_eq!(moving(&mut app).kind(), coming);
    assert_eq!(held(&mut app).unwrap().kind(), going);
}

#[test]
fn ホールドのあとは_dcd_の間だけ自動移動が止まる() {
    // 左を押し続けて自動移動が始まったあと、ホールドすると、次のミノは DCD の間は動かない(固定のあとと同じ)。
    let mut app = hold_app();
    app.insert_resource(HandlingConfig {
        das_ms: 100,
        arr_ms: 30,
        dcd_ms: 200,
        sdf: 20.0,
    });
    put(&mut app, mino(MinoKind::T, 2, 7, Direction::North));
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    wait(&mut app, 200);
    assert!(moving(&mut app).index().j < 7, "自動移動で左へ動いている");
    frame(&mut app, 16, &[KeyCode::KeyC], &[]);
    let spawned = moving(&mut app).index();
    // 自動移動は押し続けているが、DCD(200ms)の間は動かない。
    frame(&mut app, 90, &[], &[]);
    assert_eq!(moving(&mut app).index(), spawned);
    // DCD が明けると、また動く。
    wait(&mut app, 300);
    assert!(moving(&mut app).index().j < spawned.j);
}

#[test]
fn ホールドとハードドロップを同時押しすると_ハードドロップで固定され_ホールドは起きない() {
    let mut app = hold_app();
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    let held_before = held(&mut app).unwrap();
    assert_eq!(held_before.state(), MinoState::Hold { locked: false });
    let dropping = moving(&mut app);
    locked(&mut app);
    frame(&mut app, 16, &[KeyCode::KeyC, KeyCode::Space], &[]);
    let fixed = locked(&mut app);
    assert_eq!(fixed.len(), 1);
    assert_eq!(fixed[0].mino.kind(), dropping.kind());
    // 入れ替わっていない(ホールド中のミノはそのままで、ロックもかからない)。
    assert_eq!(held(&mut app), Some(held_before));
}

#[test]
fn 固定が確定するフレームにホールドを押しても_ホールドで抜けられず固定される() {
    let mut app = hold_app();
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[KeyCode::KeyC], &[]);
    assert_eq!(locked(&mut app).len(), 1);
    assert_eq!(held(&mut app), None);
}

#[test]
fn ホールドの直後の_dcd_は_そのフレームの時間で削られない() {
    let mut app = hold_app();
    app.insert_resource(HandlingConfig {
        das_ms: 100,
        arr_ms: 30,
        dcd_ms: 200,
        sdf: 20.0,
    });
    put(&mut app, mino(MinoKind::T, 2, 7, Direction::North));
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    wait(&mut app, 200);
    // 大きい時間のフレームでホールドする。DCD は、このフレームの時間が経ったあとから数える。
    frame(&mut app, 100, &[KeyCode::KeyC], &[]);
    let spawned = moving(&mut app).index();
    frame(&mut app, 150, &[], &[]);
    assert_eq!(moving(&mut app).index(), spawned, "DCD(200ms)の途中");
    frame(&mut app, 100, &[], &[]);
    assert!(moving(&mut app).index().j < spawned.j, "DCD が明けた");
}

#[test]
fn 初回のホールドでも入れ替えでも_出たミノは同じ扱いで_そのフレームの重力を受けない() {
    // ロックダウンを2つ重ねた値(機会 4 回、猶予 500ms)。
    let mut app = battle_app_with(&[("hold", 1), ("lock_down", 2)], |player| {
        player.insert(GravityInterval::new(0.05));
    });
    let board = board_of(&mut app);
    let expected = |mino: Mino| {
        assert_eq!(mino.index(), mino.kind().spawn_index(&board));
        assert_eq!(mino.direction(), Direction::North);
        assert_eq!(
            mino.state(),
            MinoState::Move {
                count: 4,
                timer: Duration::from_millis(500),
                lock_time: Duration::from_millis(500),
                last_rotation: None,
                lowest: mino.index().i,
                count_max: 4,
            }
        );
    };
    // 初回(次のミノが出る)。重力が何回分も溜まるフレーム(250ms)でも、出たミノは動かない。
    frame(&mut app, 250, &[KeyCode::KeyC], &[KeyCode::KeyC]);
    expected(moving(&mut app));
    tap(&mut app, KeyCode::Space);
    // 入れ替え(ホールド中のミノが出る)。
    let coming = held(&mut app).unwrap().kind();
    frame(&mut app, 250, &[KeyCode::KeyC], &[KeyCode::KeyC]);
    assert_eq!(moving(&mut app).kind(), coming);
    expected(moving(&mut app));
}

#[test]
fn ホールド入れ替えで出現位置がふさがっていれば_他操作を同時押ししてもブロックアウト敗北する() {
    let (mut app, coming, going) = blocked_swap_app();
    frame_held(
        &mut app,
        16,
        &[KeyCode::KeyC, KeyCode::KeyA, KeyCode::KeyK],
        &[],
    );
    assert!(is_defeated(&mut app));
    assert_eq!(moving(&mut app).kind(), coming);
    assert_eq!(held(&mut app).unwrap().kind(), going);
    assert!(locked(&mut app).is_empty());
}

#[test]
fn ホールドできないルールでは_ホールドキーを同時押ししても通常操作が妨げられない() {
    let mut app = app();
    put(&mut app, mino(MinoKind::T, 2, 5, Direction::North));
    frame(&mut app, 16, &[KeyCode::KeyC, KeyCode::KeyA], &[]);
    assert_eq!(held(&mut app), None);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 4 });
}
