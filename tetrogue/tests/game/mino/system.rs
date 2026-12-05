use crate::fixtures::{
    BOTTOM, activate_debuff, app, battle_app_with, battle_app_with_relics, block, board_of,
    definition, edited, floating_t, frame, frame_held, go, grant_cards, grounded_t, is_defeated,
    locked, mino, mino_with_lock, moving, next_count, player, put, score_of, set_board, table_of,
    wait,
};
use bevy::input::keyboard::KeyCode;
use bevy::prelude::{ChildOf, Entity, With};
use num_complex::Complex;
use std::time::Duration;
use tetris_core::logic::mino::MinoLogic;
use tetrogue::game::core::models::mino::{Direction, Index, LockDownState, Mino, MinoKind};
use tetrogue::game::core::services::logic::mino::MinoService;
use tetrogue::game::mino::component::{
    Controller, FastFall, Ghost, Gravity, GravityInterval, LockDownRule, NoRotateCcw,
    RESETS_PER_STACK, Shift, SoftDrop, Srs,
};
use tetrogue::game::shared::component::{ActiveDebuff, Caption, Card, Debuff, Player};
use tetrogue::game::shared::config::BoardConfig;
use tetrogue::game::shared::schedule::AppState;

fn state_of(mino: &Mino) -> (u32, u64, u64) {
    let lock_down = mino.lock_down();
    (
        lock_down.count(),
        lock_down.timer().as_millis() as u64,
        lock_down.lock_time().as_millis() as u64,
    )
}

#[test]
fn 左右キーで1マス動く() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 2 });
    frame(&mut app, 16, &[], &[KeyCode::KeyA]);
    frame(&mut app, 16, &[KeyCode::KeyD], &[]);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 3 });
}

#[test]
fn 壁の手前で止まる() {
    let mut app = app();
    put(&mut app, mino(MinoKind::T, 2, 0, Direction::North));
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    assert_eq!(moving(&mut app).index(), Index { i: 2, j: 0 });
}

#[test]
fn 押し続けると_das_のあと自動で動く() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    (0..20).for_each(|_| frame(&mut app, 16, &[], &[]));
    // 離していないので、DAS と ARR で壁まで動く。
    assert_eq!(moving(&mut app).index().j, 0);
}

#[test]
fn キーで回転する() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyK], &[]);
    assert_eq!(moving(&mut app).direction(), Direction::East);
    frame(&mut app, 16, &[KeyCode::KeyJ], &[KeyCode::KeyK]);
    assert_eq!(moving(&mut app).direction(), Direction::North);
    frame(&mut app, 16, &[KeyCode::KeyL], &[KeyCode::KeyJ]);
    assert_eq!(moving(&mut app).direction(), Direction::South);
}

#[test]
fn 壁で回転に失敗するとミノは変わらない() {
    let mut app = app();
    // 縦の I が左の壁に接している。回すと壁の外にはみ出す(壁蹴りはしない)。
    let i = mino(MinoKind::I, 2, -2, Direction::East);
    put(&mut app, i);
    frame(&mut app, 16, &[KeyCode::KeyK], &[]);
    assert_eq!(moving(&mut app), i);
    frame(&mut app, 16, &[KeyCode::KeyJ], &[KeyCode::KeyK]);
    assert_eq!(moving(&mut app), i);
}

#[test]
fn 重力で時間が経つと1マス落ちる() {
    let mut app = app();
    put(&mut app, floating_t());
    wait(&mut app, 500);
    assert_eq!(moving(&mut app).index().i, 2);
    wait(&mut app, 600);
    assert_eq!(moving(&mut app).index().i, 3);
}

#[test]
fn ソフトドロップは速く落とし_1マスにつき1点() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 100, &[KeyCode::KeyS], &[]);
    // sdf 20 倍で 2 秒ぶん進むので、2マス落ちる。
    assert_eq!(moving(&mut app).index().i, 4);
    assert_eq!(score_of(&mut app).score(), 2);
}

#[test]
fn ハードドロップは着地して固定し_落下したセルぶん加点する() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyW], &[]);
    let board = board_of(&mut app);
    let id = Complex::new(MinoKind::T.id(), 0);
    assert_eq!(board.rows()[BOTTOM as usize][3..6], [id, id, id]);
    assert_eq!(board.rows()[BOTTOM as usize - 1][4], id);
    // 36 マス落ちて 2 点ずつ。
    assert_eq!(score_of(&mut app).score(), 72);
    // 次のミノが出ている。
    assert_eq!(moving(&mut app).index().i, 19);
}

#[test]
fn ロックダウンなしでは接地した瞬間に固定される() {
    let mut app = app();
    put(&mut app, grounded_t());
    frame(&mut app, 16, &[], &[]);
    let board = board_of(&mut app);
    assert_eq!(
        board.rows()[BOTTOM as usize][3],
        Complex::new(MinoKind::T.id(), 0)
    );
    assert_eq!(locked(&mut app).len(), 1);
}

#[test]
fn 空中のミノは回数が_0_でも固定しない() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[], &[]);
    assert_eq!(moving(&mut app), floating_t());
    assert!(locked(&mut app).is_empty());
    assert!(
        board_of(&mut app)
            .rows()
            .iter()
            .all(|line| line.iter().all(|&c| c == Complex::ZERO))
    );
}

#[test]
fn ロックダウンの猶予があれば_猶予が尽きるまで固定されない() {
    let mut app = app();
    put(
        &mut app,
        mino_with_lock(MinoKind::T, BOTTOM - 1, 3, Direction::North, 3, 500, 500),
    );
    wait(&mut app, 100);
    assert!(locked(&mut app).is_empty());
    assert_eq!(state_of(&moving(&mut app)), (3, 400, 500));
    wait(&mut app, 300);
    assert!(locked(&mut app).is_empty());
    // 猶予が尽きた更新で固定される。
    wait(&mut app, 200);
    assert_eq!(locked(&mut app).len(), 1);
}

#[test]
fn 接地中の移動と回転は猶予をやり直す() {
    let mut app = app();
    put(
        &mut app,
        mino_with_lock(MinoKind::O, BOTTOM - 1, 3, Direction::North, 3, 500, 500),
    );
    wait(&mut app, 300);
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    assert_eq!(state_of(&moving(&mut app)), (2, 484, 500));
    frame(&mut app, 16, &[KeyCode::KeyK], &[KeyCode::KeyA]);
    assert_eq!(state_of(&moving(&mut app)).0, 1);
    assert!(locked(&mut app).is_empty());
}

#[test]
fn やり直しを使い切ると固定される() {
    let mut app = app();
    put(
        &mut app,
        mino_with_lock(MinoKind::O, BOTTOM - 1, 3, Direction::North, 2, 500, 500),
    );
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    assert!(locked(&mut app).is_empty());
    frame(&mut app, 16, &[], &[KeyCode::KeyA]);
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    assert_eq!(locked(&mut app).len(), 1);
}

#[test]
fn 空中の移動は猶予をやり直さない() {
    let mut app = app();
    put(
        &mut app,
        mino_with_lock(MinoKind::T, 2, 3, Direction::North, 3, 500, 500),
    );
    frame(&mut app, 16, &[KeyCode::KeyA], &[]);
    assert_eq!(state_of(&moving(&mut app)), (3, 500, 500));
}

#[test]
fn ライン消去は点数と_locked_に出る() {
    let mut app = app();
    // 最下段の右4マスだけ空け、横の I で埋める。
    set_board(
        &mut app,
        edited(&crate::fixtures::empty_board(), |i, j, cell| {
            // 最下段の左6マスと、パーフェクトクリアにならないための1マス。
            if (i == BOTTOM && j < 6) || (i == BOTTOM - 5 && j == 0) {
                block()
            } else {
                cell
            }
        }),
    );
    put(&mut app, mino(MinoKind::I, 2, 6, Direction::North));
    frame(&mut app, 16, &[KeyCode::KeyW], &[]);
    let board = board_of(&mut app);
    assert!(
        board.rows()[BOTTOM as usize]
            .iter()
            .all(|&c| c == Complex::ZERO)
    );
    let messages = locked(&mut app);
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].rows, vec![BOTTOM as usize]);
    assert_eq!(messages[0].result.lines, 1);
    assert_eq!(messages[0].result.points, 100);
    assert_eq!(messages[0].mino.kind(), MinoKind::I);
    assert_eq!(messages[0].cells.len(), 4);
    let score = score_of(&mut app);
    assert_eq!(score.lines(), 1);
    // ハードドロップ 36 マス(72 点)と、1 ライン(100 点)。
    assert_eq!(score.score(), 172);
}

#[test]
fn 消える数を下げた盤面では_満たない行も消え_消えた行が_locked_に載る() {
    let mut app = app();
    // 最下段の左5マスと、パーフェクトクリアにならないための1マス。I で9マスになる(消える数は9)。
    let nine = edited(&crate::fixtures::empty_board(), |i, j, cell| {
        if (i == BOTTOM && j < 5) || (i == BOTTOM - 5 && j == 0) {
            block()
        } else {
            cell
        }
    })
    .with_clear_threshold(9);
    set_board(&mut app, nine);
    put(&mut app, mino(MinoKind::I, 2, 6, Direction::North));
    frame(&mut app, 16, &[KeyCode::KeyW], &[]);
    let messages = locked(&mut app);
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].rows, vec![BOTTOM as usize]);
    assert_eq!(messages[0].result.lines, 1);
    assert_eq!(board_of(&mut app).clear_threshold(), 9);
}

#[test]
fn 隠し行だけで固定するとロックアウト() {
    let mut app = app();
    // 行 2 から下を、右端を空けて埋める(行は揃わない)。上の 2 行は空き。
    set_board(
        &mut app,
        edited(&crate::fixtures::empty_board(), |i, j, cell| {
            if i >= 2 && j < 9 { block() } else { cell }
        }),
    );
    put(&mut app, mino(MinoKind::O, 0, 3, Direction::North));
    frame(&mut app, 16, &[], &[]);
    assert_eq!(locked(&mut app).len(), 1);
    assert!(is_defeated(&mut app));
}

#[test]
fn 敗北すると操作を受け付けない() {
    let mut app = app();
    set_board(
        &mut app,
        edited(&crate::fixtures::empty_board(), |i, j, cell| {
            if i >= 2 && j < 9 { block() } else { cell }
        }),
    );
    put(&mut app, mino(MinoKind::O, 0, 3, Direction::North));
    frame_held(&mut app, 16, &[], &[]);
    assert!(is_defeated(&mut app));
    let before = board_of(&mut app);
    let count = next_count(&mut app);
    frame_held(&mut app, 16, &[KeyCode::KeyW], &[]);
    assert_eq!(board_of(&mut app), before);
    assert_eq!(next_count(&mut app), count);
}

#[test]
fn ミノの_fall_は盤面を見ない() {
    // 固定の system が接地を先に確かめるのは、`lock` が接地を見ないため。
    let t = MinoService::fall(floating_t());
    assert_eq!(t.index().i, 3);
}

#[test]
fn プレイヤーに基準のルールの値が付く() {
    let mut app = app();
    let world = app.world_mut();
    let lock_down = *world
        .query_filtered::<&LockDownRule, With<Player>>()
        .single(world)
        .unwrap();
    // 操作の状態は、プレイヤーではなく、戦闘ごとの `Controller` が持つ。
    let gravity = world
        .query_filtered::<&Gravity, bevy::prelude::With<Controller>>()
        .single(world)
        .unwrap();
    let config = BoardConfig::load();
    assert_eq!(gravity.seconds(), config.gravity_seconds);
    assert_eq!(lock_down, LockDownRule::default());
    assert_eq!(lock_down.time(), Duration::from_millis(500));
    assert_eq!(world.query::<&Shift>().iter(world).count(), 1);
    assert_eq!(world.query::<&SoftDrop>().iter(world).count(), 1);
}

/// 東向きの T の左にブロックを置いて、北向きに戻す(反時計回り)と、その場では置けない配置にする。
fn blocked_on_left(app: &mut bevy::prelude::App) -> Mino {
    let t = mino(MinoKind::T, 30, 3, Direction::East);
    put(app, t);
    set_board(
        app,
        edited(&crate::fixtures::empty_board(), |i, j, cell| {
            if (i, j) == (31, 3) { block() } else { cell }
        }),
    );
    t
}

#[test]
fn 回転のルールは既定で_normal_で_壁蹴りしない() {
    let mut app = app();
    let t = blocked_on_left(&mut app);
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_eq!(moving(&mut app), t);
}

#[test]
fn 回転のルールが_srs_なら壁蹴りできる() {
    let mut app = battle_app_with_relics(&[("srs", 1)]);
    blocked_on_left(&mut app);
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    let rotated = moving(&mut app);
    assert_eq!(rotated.direction(), Direction::North);
    assert_eq!(rotated.index(), Index { i: 30, j: 4 });
}

#[test]
fn 回転のルールは_srs_の印の有無で切り替わる() {
    let mut app = app();
    let t = blocked_on_left(&mut app);
    let world = app.world_mut();
    let player = world
        .query_filtered::<Entity, With<Player>>()
        .single(world)
        .unwrap();
    world.entity_mut(player).insert(Srs);
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_ne!(moving(&mut app), t, "Srs があれば壁蹴りで回る");
}

#[test]
fn srs_の印がなければ_壁蹴りなしの回転だけが動く() {
    let mut app = battle_app_with_relics(&[("srs", 1)]);
    let t = blocked_on_left(&mut app);
    let world = app.world_mut();
    let player = world
        .query_filtered::<Entity, With<Player>>()
        .single(world)
        .unwrap();
    assert!(world.entity(player).contains::<Srs>());
    world.entity_mut(player).remove::<Srs>();
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_eq!(moving(&mut app), t, "Srs がなければ壁蹴りで回らない");
}

#[test]
fn プレイヤーに回転と_ゴーストの印は付かない() {
    let mut app = app();
    let world = app.world_mut();
    // 定義(親を持たない)は印の部品を持つが、`Player` には付かない。
    let mut srs = world.query_filtered::<(), (With<Player>, With<Srs>)>();
    assert_eq!(srs.iter(world).count(), 0);
    let mut ghost = world.query_filtered::<(), (With<Player>, With<Ghost>)>();
    assert_eq!(ghost.iter(world).count(), 0);
}

// 最下行を更新したときの、ロックダウンのやり直し(ガイドライン)

/// やり直しを使った(機会 4 のうち 1 が残り、残りの猶予 120ms)、`i` 行目の空中の T。最下行は `lowest`。
fn used_up_t(i: i32, lowest: i32) -> Mino {
    Mino::new(
        MinoKind::T,
        Index { i, j: 3 },
        Direction::North,
        LockDownState::new(
            1,
            Duration::from_millis(120),
            Duration::from_millis(500),
            None,
            lowest,
            4,
        ),
    )
}

fn fast_gravity_app() -> bevy::prelude::App {
    battle_app_with(&[], |player| {
        player.insert(GravityInterval::new(0.1));
    })
}

#[test]
fn 重力で最下行を更新すると_回数と猶予が戻る() {
    let mut app = fast_gravity_app();
    put(&mut app, used_up_t(10, 10));
    frame(&mut app, 250, &[], &[]);
    let fallen = moving(&mut app);
    assert!(fallen.index().i > 10);
    assert_eq!(state_of(&fallen), (4, 500, 500));
    assert_eq!(fallen.lock_down().lowest(), fallen.index().i);
}

#[test]
fn 重力で落ちても_最下行を更新しなければ戻らない() {
    let mut app = fast_gravity_app();
    put(&mut app, used_up_t(10, 30));
    frame(&mut app, 250, &[], &[]);
    let fallen = moving(&mut app);
    assert!(fallen.index().i > 10 && fallen.index().i < 30);
    assert_eq!(state_of(&fallen), (1, 120, 500));
}

#[test]
fn ソフトドロップでも最下行を更新すると戻る() {
    let mut app = app();
    put(&mut app, used_up_t(10, 10));
    (0..4).for_each(|_| frame(&mut app, 16, &[KeyCode::KeyS], &[]));
    let fallen = moving(&mut app);
    assert!(fallen.index().i > 10);
    assert_eq!(state_of(&fallen), (4, 500, 500));
}

#[test]
fn 回転では最下行を更新せず_回数も猶予も変わらない() {
    let mut app = app();
    put(&mut app, used_up_t(10, 10));
    frame(&mut app, 16, &[KeyCode::KeyK], &[]);
    let rotated = moving(&mut app);
    assert_eq!(rotated.direction(), Direction::East);
    assert_eq!(rotated.index().i, 10);
    assert_eq!(state_of(&rotated), (1, 120, 500));
}

#[test]
fn 足場から外れて下の行に落ちると_使い切ったやり直しが戻る() {
    let mut app = battle_app_with_relics(&[("lock_down", 2)]);
    // 行 30 の左5マスだけの足場。T は、足場の上(行 28・29)に、4回のやり直しを持って乗る。
    set_board(
        &mut app,
        edited(&crate::fixtures::empty_board(), |i, j, cell| {
            if i == 30 && j < 5 { block() } else { cell }
        }),
    );
    put(
        &mut app,
        mino_with_lock(MinoKind::T, 28, 3, Direction::North, 4, 500, 500),
    );
    frame(&mut app, 16, &[KeyCode::KeyD], &[]);
    assert_eq!(state_of(&moving(&mut app)).0, 3);
    frame(&mut app, 16, &[], &[KeyCode::KeyD]);
    frame(&mut app, 16, &[KeyCode::KeyD], &[]);
    // 足場の外へ出た(空中)。これまでに2回使った。
    assert_eq!(moving(&mut app).index(), Index { i: 28, j: 5 });
    assert_eq!(state_of(&moving(&mut app)).0, 2);
    frame(&mut app, 16, &[], &[KeyCode::KeyD]);
    wait(&mut app, 1000);
    let fallen = moving(&mut app);
    assert!(fallen.index().i > 28);
    assert_eq!(state_of(&fallen), (4, 500, 500));
}

#[test]
fn ロックダウンなしでは_落ちても回数と猶予は_0_のまま() {
    let mut app = fast_gravity_app();
    put(&mut app, mino(MinoKind::T, 10, 3, Direction::North));
    frame(&mut app, 250, &[], &[]);
    let fallen = moving(&mut app);
    assert!(fallen.index().i > 10);
    assert_eq!(state_of(&fallen), (0, 0, 0));
    // 接地すれば、これまでどおりすぐに固定される。
    let locks = (0..60)
        .map(|_| {
            frame(&mut app, 100, &[], &[]);
            locked(&mut app).len()
        })
        .sum::<usize>();
    assert!(locks >= 1);
}

#[test]
fn ロックダウンの説明は_猶予とやり直しの定数と合っている() {
    let mut app = battle_app_with_relics(&[]);
    let entity = definition(&mut app, "lock_down");
    let text = app.world().get::<Caption>(entity).unwrap().text();
    assert!(text.contains(&format!("{RESETS_PER_STACK}回")), "{text}");
}

// ボスのデバフ(加速、回転制限)

#[test]
fn 加速と回転制限のデバフの定義がある() {
    let mut app = app();
    let world = app.world_mut();
    let mut fast =
        world.query_filtered::<&FastFall, (With<Debuff>, bevy::prelude::Without<ActiveDebuff>)>();
    assert_eq!(
        fast.iter(world).map(|f| f.multiplier()).collect::<Vec<_>>(),
        vec![2.0]
    );
    let mut no_ccw = world.query_filtered::<(), (
        With<NoRotateCcw>,
        With<Debuff>,
        bevy::prelude::Without<ActiveDebuff>,
    )>();
    assert_eq!(no_ccw.iter(world).count(), 1);
}

#[test]
fn 加速が発動していると_自動落下が2倍速くなる() {
    let mut app = app();
    activate_debuff(&mut app, "fast_fall");
    put(&mut app, floating_t());
    // 実時間 400ms は 800ms ぶん。まだ落ちない。
    wait(&mut app, 400);
    assert_eq!(moving(&mut app).index().i, 2);
    // 実時間 600ms は 1200ms ぶん。1マス落ちる(加速なしなら 1 秒より前は落ちない)。
    wait(&mut app, 200);
    assert_eq!(moving(&mut app).index().i, 3);
}

#[test]
fn 加速が発動していると_ソフトドロップも倍率ぶん速くなる() {
    let mut app = app();
    activate_debuff(&mut app, "fast_fall");
    put(&mut app, floating_t());
    frame(&mut app, 100, &[KeyCode::KeyS], &[]);
    // sdf 20 倍と加速 2 倍で 4 秒ぶん進むので、4マス落ちる。
    assert_eq!(moving(&mut app).index().i, 6);
    assert_eq!(score_of(&mut app).score(), 4);
}

#[test]
fn 加速が発動していても_ロックダウンの猶予は実時間で進む() {
    let mut app = app();
    activate_debuff(&mut app, "fast_fall");
    put(
        &mut app,
        mino_with_lock(MinoKind::T, BOTTOM - 1, 3, Direction::North, 3, 500, 500),
    );
    wait(&mut app, 100);
    assert!(locked(&mut app).is_empty());
    assert_eq!(state_of(&moving(&mut app)), (3, 400, 500));
    wait(&mut app, 300);
    assert!(locked(&mut app).is_empty());
    wait(&mut app, 200);
    assert_eq!(locked(&mut app).len(), 1);
}

#[test]
fn 加速は定義があるだけでは効かない() {
    let mut app = app();
    put(&mut app, floating_t());
    wait(&mut app, 600);
    assert_eq!(moving(&mut app).index().i, 2);
}

#[test]
fn 回転制限が発動していると_反時計回りだけ回らない() {
    let mut app = app();
    activate_debuff(&mut app, "no_rotate_ccw");
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_eq!(moving(&mut app).direction(), Direction::North);
    frame(&mut app, 16, &[KeyCode::KeyK], &[KeyCode::KeyJ]);
    assert_eq!(moving(&mut app).direction(), Direction::East);
    frame(&mut app, 16, &[KeyCode::KeyL], &[KeyCode::KeyK]);
    assert_eq!(moving(&mut app).direction(), Direction::West);
}

#[test]
fn 回転制限で無視した反時計回りは_接地中の猶予をやり直さない() {
    let mut app = app();
    activate_debuff(&mut app, "no_rotate_ccw");
    put(
        &mut app,
        mino_with_lock(MinoKind::T, BOTTOM - 1, 3, Direction::North, 3, 500, 500),
    );
    wait(&mut app, 300);
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    let mino = moving(&mut app);
    assert_eq!(mino.direction(), Direction::North);
    assert_eq!(state_of(&mino), (3, 184, 500));
}

#[test]
fn 回転制限は_srs_でも反時計回りを止める() {
    let mut app = battle_app_with_relics(&[("srs", 1)]);
    activate_debuff(&mut app, "no_rotate_ccw");
    let t = blocked_on_left(&mut app);
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_eq!(moving(&mut app), t);
    frame(&mut app, 16, &[KeyCode::KeyK], &[KeyCode::KeyJ]);
    assert_eq!(moving(&mut app).direction(), Direction::South);
}

#[test]
fn 回転制限は定義があるだけでは効かない() {
    let mut app = app();
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_eq!(moving(&mut app).direction(), Direction::West);
}

// 代償つき強化カード(回転制限の代償、落下加速の代償)

/// プレイヤーが持っているカードをすべて手放す。
fn drop_cards(app: &mut bevy::prelude::App) {
    let p = player(app);
    let world = app.world_mut();
    let owned = world
        .query_filtered::<(Entity, &ChildOf), With<Card>>()
        .iter(world)
        .filter(|(_, child_of)| child_of.parent() == p)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for entity in owned {
        world.despawn(entity);
    }
}

#[test]
fn 回転制限の代償カードは_反時計回りを止め_消去スコア倍率を40パーセント上げる() {
    // Normal 回転で反時計回りだけが止まり、消去スコア倍率が 140% になる。
    let mut app = app();
    grant_cards(&mut app, &[("tradeoff_no_rotate_ccw", 1)]);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 140);
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_eq!(moving(&mut app).direction(), Direction::North);
    frame(&mut app, 16, &[KeyCode::KeyK], &[KeyCode::KeyJ]);
    assert_eq!(moving(&mut app).direction(), Direction::East);
    frame(&mut app, 16, &[KeyCode::KeyL], &[KeyCode::KeyK]);
    assert_eq!(moving(&mut app).direction(), Direction::West);

    // 手放して戦闘を作り直すと、元に戻る。
    drop_cards(&mut app);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 100);
    put(&mut app, floating_t());
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_eq!(moving(&mut app).direction(), Direction::West);

    // SRS でも反時計回りを止める。
    let mut app = battle_app_with_relics(&[("srs", 1)]);
    grant_cards(&mut app, &[("tradeoff_no_rotate_ccw", 1)]);
    go(&mut app, AppState::Battle);
    let t = blocked_on_left(&mut app);
    frame(&mut app, 16, &[KeyCode::KeyJ], &[]);
    assert_eq!(moving(&mut app), t);
    frame(&mut app, 16, &[KeyCode::KeyK], &[KeyCode::KeyJ]);
    assert_eq!(moving(&mut app).direction(), Direction::South);
}

#[test]
fn 落下加速の代償カードは_レベルごとに自動落下を50パーセント速め_消去スコア倍率を25パーセントずつ上げる()
 {
    // Lv1: 1.5 倍速・消去スコア 125%。
    let mut app = app();
    grant_cards(&mut app, &[("tradeoff_fast_fall", 1)]);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 125);
    put(&mut app, floating_t());
    // 実時間 600ms は 900ms ぶん。まだ落ちない。
    wait(&mut app, 600);
    assert_eq!(moving(&mut app).index().i, 2);
    // 実時間 700ms は 1050ms ぶん。1マス落ちる。
    wait(&mut app, 100);
    assert_eq!(moving(&mut app).index().i, 3);

    // ロックダウンの猶予は実時間のまま進む。
    put(
        &mut app,
        mino_with_lock(MinoKind::T, BOTTOM - 1, 3, Direction::North, 3, 500, 500),
    );
    wait(&mut app, 100);
    assert!(locked(&mut app).is_empty());
    assert_eq!(state_of(&moving(&mut app)), (3, 400, 500));
    wait(&mut app, 300);
    assert!(locked(&mut app).is_empty());
    wait(&mut app, 200);
    assert_eq!(locked(&mut app).len(), 1);

    // ボスの「加速」(2.0 倍)と乗算される(1.5 × 2.0 = 3.0 倍)。
    go(&mut app, AppState::Battle);
    activate_debuff(&mut app, "fast_fall");
    put(&mut app, floating_t());
    // 実時間 300ms は 900ms ぶん。まだ落ちない。
    wait(&mut app, 300);
    assert_eq!(moving(&mut app).index().i, 2);
    // 実時間 400ms は 1200ms ぶん。1マス落ちる。
    wait(&mut app, 100);
    assert_eq!(moving(&mut app).index().i, 3);

    // Lv2: 2.0 倍速・消去スコア 150%。
    grant_cards(&mut app, &[("tradeoff_fast_fall", 1)]);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 150);
    put(&mut app, floating_t());
    wait(&mut app, 400);
    assert_eq!(moving(&mut app).index().i, 2);
    wait(&mut app, 200);
    assert_eq!(moving(&mut app).index().i, 3);

    // 手放して戦闘を作り直すと、等速(1.0 倍)と 100% に戻る。
    drop_cards(&mut app);
    go(&mut app, AppState::Battle);
    assert_eq!(table_of(&mut app).clear_percent(), 100);
    put(&mut app, floating_t());
    wait(&mut app, 600);
    assert_eq!(moving(&mut app).index().i, 2);
}
