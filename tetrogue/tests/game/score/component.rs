use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::score::component::{
    B2bBonus, ClearBonus, ComboBonus, PerfectClearBonus, SpinBonus,
};

#[test]
fn カードの効果は_1レベルごとのパーセントを持つ() {
    assert_eq!(SpinBonus::new(MinoKind::T, 20).percent(), 20);
    assert_eq!(SpinBonus::new(MinoKind::T, 20).kind(), MinoKind::T);
    assert_eq!(ComboBonus::new(30).percent(), 30);
    assert_eq!(B2bBonus::new(40).percent(), 40);
    assert_eq!(PerfectClearBonus::new(50).percent(), 50);
    assert_eq!(ClearBonus::new(25).percent(), 25);
}
