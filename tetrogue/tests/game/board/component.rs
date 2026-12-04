use std::time::Duration;
use tetrogue::game::board::component::{DefeatCause, Defeated, MISS_PAUSE};

#[test]
fn defeated_は原因を持ち_止まる時間はまだ終わっていない() {
    let defeated = Defeated::new(DefeatCause::LockOut);
    assert_eq!(defeated.cause(), DefeatCause::LockOut);
    assert!(!defeated.finished());
}

#[test]
fn defeated_は止まる時間が経つと終わる() {
    let mut defeated = Defeated::new(DefeatCause::TopOut);
    defeated.tick(MISS_PAUSE - Duration::from_millis(1));
    assert!(!defeated.finished());
    defeated.tick(Duration::from_millis(1));
    assert!(defeated.finished());
    // 終わったあとに進めても、終わったまま。
    defeated.tick(Duration::from_secs(10));
    assert!(defeated.finished());
}

#[test]
fn 止まる時間は_1_5_秒() {
    assert_eq!(MISS_PAUSE, Duration::from_millis(1500));
}
