use tetrogue::game::relic::component::Offer;
use tetrogue::game::shared::config::RelicKind;

#[test]
fn 提示は種類を持つ() {
    assert_eq!(Offer::new(RelicKind::Hold).kind(), RelicKind::Hold);
}
