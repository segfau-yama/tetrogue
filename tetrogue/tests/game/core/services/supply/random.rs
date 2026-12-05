use tetris_core::services::supply::SupplyService;
use tetrogue::game::core::models::mino::MinoKind;
use tetrogue::game::core::services::supply::random::{RandomSupply, SUPPLY_LEN};

#[test]
fn supply_は_supply_len_個のミノの種類を返す() {
    let supplied = <RandomSupply as SupplyService>::supply();
    assert_eq!(supplied.len(), SUPPLY_LEN);
    assert!(supplied.iter().all(|kind| MinoKind::ALL.contains(kind)));
}

#[test]
fn supply_は種類が偏ってよい完全ランダム() {
    // 7種1巡ではない: 十分な回数を引けば、1回の供給の中で同じ種類が重なることがある。
    let any_duplicate = (0..200).any(|_| {
        let kinds = <RandomSupply as SupplyService>::supply();
        kinds
            .iter()
            .any(|kind| kinds.iter().filter(|k| *k == kind).count() > 1)
    });
    assert!(any_duplicate);
}
