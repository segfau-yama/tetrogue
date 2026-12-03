use tetrogue::game::core::services::spawn::random::NEXT_LEN;
use tetrogue::game::next::component::NextVisible;

#[test]
fn 古典ルールでは表示数が_0() {
    assert_eq!(NextVisible::default().count(), 0);
}

#[test]
fn 表示数は_next_len_以下に切り詰める() {
    assert_eq!(NextVisible::new(3).count(), 3);
    assert_eq!(NextVisible::new(NEXT_LEN).count(), NEXT_LEN);
    assert_eq!(NextVisible::new(NEXT_LEN + 5).count(), NEXT_LEN);
}
