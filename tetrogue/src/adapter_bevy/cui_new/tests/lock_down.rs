use crate::adapter_bevy::cui_new::models::CuiLockDown;
use std::time::Duration;

const DELAY: Duration = Duration::from_millis(500);

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// 接地してタイマーが始まった状態(行 10、上限 3)。
fn grounded() -> CuiLockDown {
    CuiLockDown::new(10, 3).tick(true, ms(16), DELAY).0
}

#[test]
fn tick_starts_timer_when_grounded() {
    let (state, locked) = CuiLockDown::new(10, 3).tick(true, ms(16), DELAY);
    assert!(!locked);
    assert_eq!(state, CuiLockDown::new(10, 3).moved(true));
}

#[test]
fn tick_locks_when_timer_expires() {
    let (state, locked) = grounded().tick(true, ms(499), DELAY);
    assert!(!locked);
    let (_, locked) = state.tick(true, ms(1), DELAY);
    assert!(locked);
}

#[test]
fn tick_stops_timer_when_not_grounded() {
    let (state, locked) = grounded().tick(true, ms(300), DELAY);
    assert!(!locked);
    let (state, locked) = state.tick(false, ms(300), DELAY);
    assert!(!locked);
    assert_eq!(state, CuiLockDown::new(10, 3));
    // 次に接地したときは、0 から始まる。
    let (_, locked) = state
        .tick(true, ms(300), DELAY)
        .0
        .tick(true, ms(499), DELAY);
    assert!(!locked);
}

#[test]
fn moved_while_grounded_resets_timer_and_uses_a_reset() {
    let (state, _) = grounded().tick(true, ms(400), DELAY);
    let moved = state.moved(true);
    // タイマーは 0 に戻り、残りは1つ減る。
    assert_ne!(moved, state);
    let (_, locked) = moved.tick(true, ms(499), DELAY);
    assert!(!locked);
    // 上限は3回。1回使ったので、残りは2回。
    let spent = moved.moved(true).moved(true);
    assert_ne!(moved.moved(true), moved);
    assert_eq!(spent.moved(true), spent);
}

#[test]
fn moved_does_not_reset_after_resets_run_out() {
    let spent = grounded().moved(true).moved(true).moved(true);
    let (state, locked) = spent.tick(true, ms(300), DELAY);
    assert!(!locked);
    // 残りが 0 なので、タイマーは戻らず進み続ける。
    let after = state.moved(true);
    assert_eq!(after, state);
    let (_, locked) = after.tick(true, ms(200), DELAY);
    assert!(locked);
}

#[test]
fn moved_to_air_stops_timer_without_using_a_reset() {
    let (state, _) = grounded().tick(true, ms(300), DELAY);
    let airborne = state.moved(false);
    assert_eq!(airborne, CuiLockDown::new(10, 3));
    // 残りは減っていないので、次に接地してから3回戻せる。
    let landed = airborne.moved(true);
    let spent = landed.moved(true).moved(true).moved(true);
    assert_ne!(spent, landed.moved(true).moved(true));
    assert_eq!(spent.moved(true), spent);
}

#[test]
fn moved_onto_ground_starts_timer_without_using_a_reset() {
    let landed = CuiLockDown::new(10, 3).moved(true);
    assert_eq!(landed, grounded());
    // 3回戻せる。
    let spent = landed.moved(true).moved(true).moved(true);
    assert_eq!(spent.moved(true), spent);
    assert_ne!(landed.moved(true), landed);
}

#[test]
fn fell_below_lowest_restores_resets() {
    let spent = grounded().moved(true).moved(true).moved(true);
    let fell = spent.fell(11);
    assert_ne!(fell, spent);
    // 回数が戻っているので、移動で戻せる。
    let (state, _) = fell.tick(true, ms(300), DELAY);
    assert_ne!(state.moved(true), state);
    // 次に最も低い行は 11 になる。
    assert_eq!(fell.fell(11), fell);
}

#[test]
fn fell_to_same_or_higher_row_does_not_restore_resets() {
    let spent = grounded().moved(true).moved(true).moved(true);
    assert_eq!(spent.fell(10), spent);
    assert_eq!(spent.fell(9), spent);
    assert_eq!(spent.fell(i32::MIN), spent);
}

#[test]
fn renew_starts_over_keeping_limit() {
    let spent = grounded().moved(true).moved(true).moved(true).fell(11);
    let renewed = spent.renew(2);
    assert_eq!(renewed, CuiLockDown::new(2, 3));
    // 最も低い行も新しくなる。
    assert_eq!(renewed.fell(2), renewed);
    assert_ne!(renewed.fell(3), renewed);
}

#[test]
fn zero_delay_locks_on_the_grounded_update() {
    let (_, locked) = CuiLockDown::new(10, 3).tick(true, Duration::ZERO, Duration::ZERO);
    assert!(locked);
    let (_, locked) = CuiLockDown::new(10, 3).tick(false, ms(16), Duration::ZERO);
    assert!(!locked);
}

#[test]
fn zero_limit_never_resets() {
    let state = CuiLockDown::new(10, 0).moved(true);
    assert_eq!(state.moved(true), state);
    assert_eq!(state.fell(11).moved(true), state.fell(11));
}
