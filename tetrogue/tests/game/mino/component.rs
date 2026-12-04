use crate::fixtures::{mino, mino_with_lock, next_mino};
use std::time::Duration;
use tetrogue::game::core::models::mino::{Direction, Index, Mino, MinoKind, MinoState};
use tetrogue::game::mino::component::{
    GhostVisible, LockDown, RotationRule, Shift, ShiftKeys, ShiftMove, Side,
};
use tetrogue::game::shared::config::HandlingConfig;

fn handling(arr_ms: u32, dcd_ms: u32) -> HandlingConfig {
    HandlingConfig {
        das_ms: 100,
        arr_ms,
        dcd_ms,
        sdf: 20.0,
    }
}

fn right(pressed: bool) -> ShiftKeys {
    ShiftKeys {
        right_held: true,
        right_pressed: pressed,
        ..ShiftKeys::default()
    }
}

#[test]
fn lock_down_の初期値は古典ルール() {
    assert_eq!(LockDown::default(), LockDown::new(0, Duration::ZERO));
}

#[test]
fn 回転とゴーストのルールの既定値は古典ルール() {
    assert_eq!(RotationRule::default(), RotationRule::Normal);
    assert!(!GhostVisible::default().visible());
    assert!(GhostVisible::new(true).visible());
}

#[test]
fn lock_down_は出たミノに値を適用し_回転の記録は残す() {
    let lock_down = LockDown::new(3, Duration::from_millis(500));
    let spawned = Mino::new(
        MinoKind::T,
        Index { i: 19, j: 3 },
        Direction::North,
        MinoState::Move {
            count: 0,
            timer: Duration::ZERO,
            lock_time: Duration::ZERO,
            last_rotation: Some(Direction::East),
            lowest: 19,
            count_max: 0,
        },
    );
    assert_eq!(
        lock_down.apply(spawned).state(),
        MinoState::Move {
            count: 3,
            timer: Duration::from_millis(500),
            lock_time: Duration::from_millis(500),
            last_rotation: Some(Direction::East),
            lowest: 19,
            count_max: 3,
        }
    );
    // 位置・向き・種類は変えない。
    assert_eq!(lock_down.apply(spawned).index(), spawned.index());
    assert_eq!(
        LockDown::default().apply(mino_with_lock(
            MinoKind::T,
            5,
            3,
            Direction::North,
            3,
            500,
            500
        )),
        mino(MinoKind::T, 5, 3, Direction::North)
    );
}

#[test]
fn lock_down_は_move_状態以外を変えない() {
    let lock_down = LockDown::new(3, Duration::from_millis(500));
    let next = next_mino(MinoKind::T, Index { i: 0, j: 0 }, 2);
    assert_eq!(lock_down.apply(next), next);
}

#[test]
fn 押した更新で1マス動く() {
    let (_, shift_move) = Shift::default().tick(right(true), &handling(30, 0), Duration::ZERO);
    assert_eq!(
        shift_move,
        Some(ShiftMove {
            side: Side::Right,
            count: 1
        })
    );
}

#[test]
fn das_を過ぎるまでは動かない() {
    let h = handling(30, 0);
    let (shift, _) = Shift::default().tick(right(true), &h, Duration::ZERO);
    let (_, shift_move) = shift.tick(right(false), &h, Duration::from_millis(50));
    assert_eq!(shift_move, None);
}

#[test]
fn das_のあとは_arr_の間隔で動く() {
    let h = handling(30, 0);
    let (shift, _) = Shift::default().tick(right(true), &h, Duration::ZERO);
    let (shift, _) = shift.tick(right(false), &h, Duration::from_millis(100));
    let (_, shift_move) = shift.tick(right(false), &h, Duration::from_millis(60));
    assert_eq!(
        shift_move,
        Some(ShiftMove {
            side: Side::Right,
            count: 2
        })
    );
}

#[test]
fn arr_が_0_なら壁まで動かす() {
    let h = handling(0, 0);
    let (shift, _) = Shift::default().tick(right(true), &h, Duration::ZERO);
    let (_, shift_move) = shift.tick(right(false), &h, Duration::from_millis(100));
    assert_eq!(
        shift_move,
        Some(ShiftMove {
            side: Side::Right,
            count: usize::MAX
        })
    );
}

#[test]
fn キーを離すと止まる() {
    let h = handling(30, 0);
    let (shift, _) = Shift::default().tick(right(true), &h, Duration::ZERO);
    let (shift, shift_move) = shift.tick(ShiftKeys::default(), &h, Duration::from_millis(500));
    assert_eq!(shift_move, None);
    assert_eq!(shift, Shift::default());
}

#[test]
fn cut_は_dcd_の間だけ自動移動を止める() {
    let h = handling(30, 200);
    let (shift, _) = Shift::default().tick(right(true), &h, Duration::ZERO);
    let (shift, _) = shift.tick(right(false), &h, Duration::from_millis(100));
    let cut = shift.cut(&h);
    let (_, shift_move) = cut.tick(right(false), &h, Duration::from_millis(100));
    assert_eq!(shift_move, None);
    let (_, shift_move) = cut.tick(right(false), &h, Duration::from_millis(250));
    assert!(shift_move.is_some());
}

#[test]
fn cut_は_dcd_が_0_なら何もしない() {
    let h = handling(30, 0);
    let (shift, _) = Shift::default().tick(right(true), &h, Duration::ZERO);
    assert_eq!(shift.cut(&h), shift);
}

#[test]
fn lock_down_の値はアクセサで読める() {
    let lock_down = LockDown::new(15, Duration::from_millis(500));
    assert_eq!(lock_down.count(), 15);
    assert_eq!(lock_down.time(), Duration::from_millis(500));
}

#[test]
fn lock_down_は回数0なら猶予0を許す() {
    assert_eq!(LockDown::new(0, Duration::ZERO), LockDown::default());
}

#[test]
#[should_panic(expected = "time は 0 より大きく")]
fn lock_down_は回数があるのに猶予0なら拒む() {
    let _ = LockDown::new(1, Duration::ZERO);
}

#[test]
fn gravity_interval_は秒数を持つ() {
    assert_eq!(
        tetrogue::game::mino::component::GravityInterval::new(0.5).seconds(),
        0.5
    );
}

#[test]
#[should_panic(expected = "重力の間隔")]
fn gravity_interval_は_0_を拒否する() {
    tetrogue::game::mino::component::GravityInterval::new(0.0);
}

#[test]
#[should_panic(expected = "重力の間隔")]
fn gravity_interval_は有限でない値を拒否する() {
    tetrogue::game::mino::component::GravityInterval::new(f32::NAN);
}
