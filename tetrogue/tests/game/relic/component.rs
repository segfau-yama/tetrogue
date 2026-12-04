use tetrogue::game::relic::component::{Decision, Offer, RewardMenu};
use tetrogue::game::shared::config::RelicKind;

#[test]
fn 提示は種類を持つ() {
    assert_eq!(Offer::new(RelicKind::Hold).kind(), RelicKind::Hold);
}

#[test]
fn 獲得画面の選択は_取るから始まり_上下で巡る() {
    let menu = RewardMenu::default();
    assert_eq!(menu.selected(), Decision::Take);
    assert_eq!(menu.down().selected(), Decision::Skip);
    assert_eq!(menu.down().down().selected(), Decision::Take);
    assert_eq!(menu.up().selected(), Decision::Skip);
    assert_eq!(menu.up().up().selected(), Decision::Take);
}
