use crate::fixtures::{
    activate_debuff, app, assert_mino_invariants, battle_app_with, battle_app_with_relics, block,
    board_of, cells, count, edited, empty_board, frame, frame_held, go, grant_cards, grounded_t,
    held, is_defeated, locked, mino, moving, put, remove_moving, set_board, table_of, tap, wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use std::time::Duration;
use tetrogue::game::core::adapter::Active;
use tetrogue::game::core::models::board::Board;
use tetrogue::game::core::models::mino::{Direction, Index, LockDownState, Mino, MinoKind};
use tetrogue::game::hold::component::{BlockHold, Hold, HoldPanel};
use tetrogue::game::mino::component::GravityInterval;
use tetrogue::game::next::component::Queued;
use tetrogue::game::shared::component::{ActiveDebuff, Debuff, Player};
use tetrogue::game::shared::config::HandlingConfig;
use tetrogue::game::shared::schedule::AppState;

/// ホールドできるルールの、1階の戦闘中のアプリ。
pub fn hold_app() -> App {
    battle_app_with_relics(&[("hold", 1)])
}

/// 待ち行列の先頭(`Queued(0)`)のミノの種類。
fn next_head(app: &mut App) -> MinoKind {
    let world = app.world_mut();
    world
        .query::<(&MinoKind, &Queued)>()
        .iter(world)
        .find(|(_, queued)| queued.count() == 0)
        .map(|(&kind, _)| kind)
        .expect("待ち行列の先頭がある")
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
    let head = next_head(&mut app);
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(held(&mut app), Some((first.kind(), true)));
    // 次のミノが、そのまま操作中になる。
    assert_eq!(moving(&mut app).kind(), head);
    assert_mino_invariants(&mut app);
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
    let held_first = held(&mut app).unwrap();
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(moving(&mut app), after_first);
    assert_eq!(held(&mut app), Some(held_first));
    assert!(held_first.1);
}

#[test]
fn 固定するとロックが解除され_入れ替えられる() {
    let mut app = hold_app();
    // 回転・移動させた状態で初回ホールドし、戻したとき出現位置と北向きに戻ることも確かめる。
    put(&mut app, mino(MinoKind::T, 5, 6, Direction::East));
    let first = moving(&mut app);
    tap(&mut app, KeyCode::KeyC);
    // ハードドロップで固定する。
    tap(&mut app, KeyCode::Space);
    assert_eq!(held(&mut app), Some((first.kind(), false)));
    let before_swap = moving(&mut app);
    tap(&mut app, KeyCode::KeyC);
    // 入れ替わって、最初のミノが出現位置・北向きで操作中になる。
    let swapped = moving(&mut app);
    assert_eq!(swapped.kind(), first.kind());
    assert_eq!(
        swapped.index(),
        first.kind().spawn_index(&board_of(&mut app))
    );
    assert_eq!(swapped.direction(), Direction::North);
    assert_eq!(held(&mut app), Some((before_swap.kind(), true)));
    // 入れ替え直後は続けてホールドできない。
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(moving(&mut app).kind(), first.kind());
    assert_eq!(held(&mut app), Some((before_swap.kind(), true)));
    // もう一度固定するとロックが解除され、再度入れ替えられる。
    tap(&mut app, KeyCode::Space);
    assert_eq!(held(&mut app), Some((before_swap.kind(), false)));
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(moving(&mut app).kind(), before_swap.kind());
    assert_mino_invariants(&mut app);
}

#[test]
fn 操作中のミノがないときはホールドしても何も起きない() {
    let mut app = hold_app();
    // 先頭の待ち行列も消して、次フレームで操作中が出ない状態にする。
    remove_moving(&mut app);
    let heads = {
        let world = app.world_mut();
        world
            .query::<(Entity, &Queued)>()
            .iter(world)
            .filter(|(_, queued)| queued.count() == 0)
            .map(|(entity, _)| entity)
            .collect::<Vec<_>>()
    };
    for head in heads {
        app.world_mut().despawn(head);
    }
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(count::<Active>(&mut app), 0);
    assert_eq!(held(&mut app), None);
    assert_mino_invariants(&mut app);
}

#[test]
fn ホールドから出たミノにも_ロックダウンの値が効く() {
    // ロックダウンを2つ持つ値(機会 7 回、猶予 500ms)。
    let mut app = battle_app_with_relics(&[("hold", 1), ("lock_down", 2)]);
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::Space);
    tap(&mut app, KeyCode::KeyC);
    assert_eq!(
        moving(&mut app).lock_down(),
        LockDownState::new(
            7,
            Duration::from_millis(500),
            Duration::from_millis(500),
            None,
            19,
            7,
        )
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
    let (coming, _) = held(&mut app).unwrap();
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
    assert_eq!(held(&mut app), Some((going, true)));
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
    assert!(!held_before.1);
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
    // ロックダウンを2つ持つ値(機会 7 回、猶予 500ms)。
    let mut app = battle_app_with(&[("hold", 1), ("lock_down", 2)], |player| {
        player.insert(GravityInterval::new(0.05));
    });
    let board = board_of(&mut app);
    let expected = |mino: Mino| {
        assert_eq!(mino.index(), mino.kind().spawn_index(&board));
        assert_eq!(mino.direction(), Direction::North);
        assert_eq!(
            mino.lock_down(),
            LockDownState::new(
                7,
                Duration::from_millis(500),
                Duration::from_millis(500),
                None,
                mino.index().i,
                7,
            )
        );
    };
    // 初回(次のミノが出る)。重力が何回分も溜まるフレーム(250ms)でも、出たミノは動かない。
    frame(&mut app, 250, &[KeyCode::KeyC], &[KeyCode::KeyC]);
    expected(moving(&mut app));
    tap(&mut app, KeyCode::Space);
    // 入れ替え(ホールド中のミノが出る)。
    let (coming, _) = held(&mut app).unwrap();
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
    assert_eq!(held(&mut app), Some((going, true)));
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

// ボスのデバフ(Hold 禁止)

#[test]
fn hold禁止のデバフの定義がある() {
    let mut app = app();
    let world = app.world_mut();
    let mut definitions =
        world.query_filtered::<(), (With<BlockHold>, With<Debuff>, Without<ActiveDebuff>)>();
    assert_eq!(definitions.iter(world).count(), 1);
}

#[test]
fn hold禁止が発動していると_holdレリックがあってもホールドできず_通常操作は妨げられない() {
    let mut app = hold_app();
    activate_debuff(&mut app, "block_hold");
    put(&mut app, mino(MinoKind::T, 2, 5, Direction::North));
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::ShiftLeft);
    assert_eq!(held(&mut app), None);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 5 });

    frame(&mut app, 16, &[KeyCode::KeyC, KeyCode::KeyA], &[]);
    assert_eq!(held(&mut app), None);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 4 });
    assert_mino_invariants(&mut app);
}

#[test]
fn hold禁止は定義があるだけでは効かない() {
    let mut app = hold_app();
    tap(&mut app, KeyCode::KeyC);
    assert!(held(&mut app).is_some());
}

// 代償つき強化カード(Hold 禁止の代償)

#[test]
fn hold禁止の代償カードは_通常階でもホールドを止め_通常操作は妨げず_消去スコア倍率を50パーセント上げる()
 {
    let mut app = hold_app();
    grant_cards(&mut app, &[("tradeoff_block_hold", 1)]);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 150);

    put(&mut app, mino(MinoKind::T, 2, 5, Direction::North));
    tap(&mut app, KeyCode::KeyC);
    tap(&mut app, KeyCode::ShiftLeft);
    assert_eq!(held(&mut app), None);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 5 });

    frame(&mut app, 16, &[KeyCode::KeyC, KeyCode::KeyA], &[]);
    assert_eq!(held(&mut app), None);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 4 });
    assert_mino_invariants(&mut app);
}
