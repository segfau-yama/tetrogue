use tetris_core::services::supply::SupplyService;
use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::core::services::supply::seven_bag::SevenBagSupply;

fn is_all(kinds: &[MinoKind]) -> bool {
    kinds.len() == MinoKind::ALL.len() && MinoKind::ALL.iter().all(|kind| kinds.contains(kind))
}

#[test]
fn supply_は7種を1つずつ返す() {
    for _ in 0..50 {
        let supplied = <SevenBagSupply as SupplyService>::supply();
        assert!(is_all(&supplied));
    }
}

#[test]
fn supply_は順番が毎回同じではない() {
    let first = <SevenBagSupply as SupplyService>::supply();
    assert!(
        (0..50).any(|_| <SevenBagSupply as SupplyService>::supply() != first),
        "50回とも同じ順番"
    );
}
