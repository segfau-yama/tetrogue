use crate::game::core::models::mino::MinoKind;
use tetris_core::services::supply::SupplyService;

/// `supply` が1回で返すミノの数。
pub const SUPPLY_LEN: usize = 7;

/// ミノの供給を行う。順番は完全ランダム(7種1巡ではない)。状態は持たない。
pub struct RandomSupply;

impl SupplyService for RandomSupply {
    type Minos = Vec<MinoKind>;

    /// 種類を、重複を許して `SUPPLY_LEN` 個選ぶ。
    fn supply() -> Vec<MinoKind> {
        (0..SUPPLY_LEN)
            .map(|_| MinoKind::ALL[rand::random_range(0..MinoKind::ALL.len())])
            .collect()
    }
}
