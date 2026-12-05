use std::time::Duration;
use tetrogue::game::core::models::mino::LockDownState;
use tetrogue::game::mino::component::{
    FallSpeed, FastFall, LockDownRule, Shift, ShiftKeys, ShiftMove, Side,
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
fn lock_down_の初期値は機会1_猶予0_5秒() {
    assert_eq!(
        LockDownRule::default(),
        LockDownRule::new(1, Duration::from_millis(500))
    );
}

#[test]
fn lock_down_は出たミノの初期状態を作る() {
    let lock_down = LockDownRule::new(3, Duration::from_millis(500));
    assert_eq!(
        lock_down.state(19),
        LockDownState::new(
            3,
            Duration::from_millis(500),
            Duration::from_millis(500),
            None,
            19,
            3,
        )
    );
    assert_eq!(
        LockDownRule::default().state(5),
        LockDownState::new(
            1,
            Duration::from_millis(500),
            Duration::from_millis(500),
            None,
            5,
            1,
        )
    );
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
    let lock_down = LockDownRule::new(15, Duration::from_millis(500));
    assert_eq!(lock_down.count(), 15);
    assert_eq!(lock_down.time(), Duration::from_millis(500));
}

#[test]
fn lock_down_は回数0なら猶予0を許す() {
    let rule = LockDownRule::new(0, Duration::ZERO);
    assert_eq!((rule.count(), rule.time()), (0, Duration::ZERO));
}

#[test]
#[should_panic(expected = "time は 0 より大きく")]
fn lock_down_は回数があるのに猶予0なら拒む() {
    let _ = LockDownRule::new(1, Duration::ZERO);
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

#[test]
fn 加速の倍率は正の有限値で作れる() {
    assert_eq!(FastFall::new(2.0).multiplier(), 2.0);
    assert_eq!(FastFall::new(0.5).multiplier(), 0.5);
}

#[test]
#[should_panic]
fn 加速の倍率が0ならパニックする() {
    FastFall::new(0.0);
}

#[test]
#[should_panic]
fn 加速の倍率が負ならパニックする() {
    FastFall::new(-1.0);
}

#[test]
#[should_panic]
fn 加速の倍率が_nan_ならパニックする() {
    FastFall::new(f32::NAN);
}

#[test]
#[should_panic]
fn 加速の倍率が無限大ならパニックする() {
    FastFall::new(f32::INFINITY);
}

#[test]
fn 落下加速の上乗せは正の有限値で作れる() {
    assert_eq!(FallSpeed::new(0.5).extra(), 0.5);
}

#[test]
#[should_panic]
fn 落下加速の上乗せが0ならパニックする() {
    FallSpeed::new(0.0);
}

#[test]
#[should_panic]
fn 落下加速の上乗せが負ならパニックする() {
    FallSpeed::new(-0.5);
}

#[test]
#[should_panic]
fn 落下加速の上乗せが_nan_ならパニックする() {
    FallSpeed::new(f32::NAN);
}

#[test]
#[should_panic]
fn 落下加速の上乗せが無限大ならパニックする() {
    FallSpeed::new(f32::INFINITY);
}
