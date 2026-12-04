use crate::fixtures::{
    app, battle_app_with_rules, frame, frame_held, held, is_defeated, mino, mino_where, moving,
    put, tap, wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::hold::component::HoldEnabled;
use tetrogue::game::mino::component::LockDown;
use tetrogue::game::shared::config::HandlingConfig;

/// ホールドできるルールの、1階の戦闘中のアプリ。
pub fn hold_app() -> App {
    battle_app_with_rules(|player| {
        player.insert(HoldEnabled::new(true));
    })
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
fn プレイヤーにホールドの既定値が付く() {
    let mut app = app();
    let world = app.world_mut();
    assert_eq!(
        *world.query::<&HoldEnabled>().single(world).unwrap(),
        HoldEnabled::default()
    );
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
    let mut app = battle_app_with_rules(|player| {
        player.insert((
            HoldEnabled::new(true),
            LockDown::new(3, Duration::from_millis(500)),
        ));
    });
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    tap(&mut app, KeyCode::KeyC);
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
fn ホールドから出たミノが置けなければ敗北する() {
    let mut app = hold_app();
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    // ホールド中のミノの出現位置をふさいで、入れ替える。
    let kind = held(&mut app).unwrap().kind();
    let index = kind.spawn_index(&crate::fixtures::board_of(&mut app));
    let spawn_cells = Mino::new(
        kind,
        index,
        tetrogue::game::core::models::mino::Direction::North,
        MinoState::Move {
            count: 0,
            timer: Duration::ZERO,
            lock_time: Duration::ZERO,
            last_rotation: None,
        },
    )
    .cells()
    .into_iter()
    .map(|cell| (cell.i, cell.j))
    .collect::<Vec<_>>();
    crate::fixtures::set_board(
        &mut app,
        crate::fixtures::edited(&crate::fixtures::empty_board(), |i, j, cell| {
            if spawn_cells.contains(&(i, j)) {
                crate::fixtures::block()
            } else {
                cell
            }
        }),
    );
    crate::fixtures::frame_held(&mut app, 16, &[KeyCode::KeyC], &[]);
    assert!(crate::fixtures::is_defeated(&mut app));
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
fn ホールドと他操作を同時押ししたフレームでは_入れ替わったミノが動かされず固定もされない() {
    let mut app = hold_app();
    let first = moving(&mut app);
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    let before_swap = moving(&mut app);
    frame(
        &mut app,
        16,
        &[KeyCode::KeyC, KeyCode::KeyA, KeyCode::KeyK, KeyCode::Space],
        &[],
    );
    let swapped = moving(&mut app);
    assert_eq!(swapped.kind(), first.kind());
    assert_eq!(swapped.direction(), Direction::North);
    assert_eq!(
        swapped.index(),
        first.kind().spawn_index(&crate::fixtures::board_of(&mut app))
    );
    assert_eq!(held(&mut app).unwrap().kind(), before_swap.kind());
    assert_eq!(
        held(&mut app).unwrap().state(),
        MinoState::Hold { locked: true }
    );
}

#[test]
fn ホールド入れ替えで出現位置がふさがっていれば_他操作を同時押ししてもブロックアウト敗北する() {
    let mut app = hold_app();
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    let kind = held(&mut app).unwrap().kind();
    let index = kind.spawn_index(&crate::fixtures::board_of(&mut app));
    let spawn_cells = Mino::new(
        kind,
        index,
        Direction::North,
        MinoState::Move {
            count: 0,
            timer: Duration::ZERO,
            lock_time: Duration::ZERO,
            last_rotation: None,
        },
    )
    .cells()
    .into_iter()
    .map(|cell| (cell.i, cell.j))
    .collect::<Vec<_>>();
    crate::fixtures::set_board(
        &mut app,
        crate::fixtures::edited(&crate::fixtures::empty_board(), |i, j, cell| {
            if spawn_cells.contains(&(i, j)) {
                crate::fixtures::block()
            } else {
                cell
            }
        }),
    );
    frame_held(
        &mut app,
        16,
        &[KeyCode::KeyC, KeyCode::KeyA, KeyCode::KeyK, KeyCode::Space],
        &[],
    );
    assert!(is_defeated(&mut app));
    assert!(crate::fixtures::locked(&mut app).is_empty());
}

#[test]
fn ホールドできないルールでは_ホールドキーを同時押ししても通常操作が妨げられない() {
    let mut app = app();
    put(&mut app, mino(MinoKind::T, 2, 5, Direction::North));
    frame(&mut app, 16, &[KeyCode::KeyC, KeyCode::KeyA], &[]);
    assert_eq!(held(&mut app), None);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 4 });
}
