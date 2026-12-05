use tetrogue::game::next::component::{NEXT_LEN, NextCount, Queued};

#[test]
fn 古典ルールでは表示数が_0() {
    assert_eq!(NextCount::default().count(), 0);
}

#[test]
fn 表示数は_next_len_以下に切り詰める() {
    assert_eq!(NextCount::new(3).count(), 3);
    assert_eq!(NextCount::new(NEXT_LEN).count(), NEXT_LEN);
    assert_eq!(NextCount::new(NEXT_LEN + 5).count(), NEXT_LEN);
}

#[test]
fn queued_は順番を持ち_1つずつ進められる() {
    let queued = Queued::new(2);
    assert_eq!(queued.count(), 2);
    let queued = queued.decrement();
    assert_eq!(queued.count(), 1);
    let queued = queued.decrement();
    assert_eq!(queued.count(), 0);
    let queued = queued.decrement();
    assert_eq!(queued.count(), 0);
}
