use crate::game::core::models::mino::MinoKind;
use std::collections::BTreeMap;
use tetris_core::services::supply::SupplyService;

/// 7種1巡の供給。7種を1つの袋にして、順番をシャッフルして返す。状態は持たない。
///
/// 補充は袋ごと(`supply` は7個)に後ろへ足すので、待ち行列は、先頭から7個ずつ必ず全種がそろう。
pub struct SevenBagSupply;

impl SupplyService for SevenBagSupply {
    type Minos = Vec<MinoKind>;

    /// 7種を1つずつ、ランダムな順で返す。
    /// ランダムな値を鍵にした `BTreeMap` に入れて、鍵の順に取り出す(鍵が同じでも、種類の番号で区別する)。
    fn supply() -> Vec<MinoKind> {
        MinoKind::ALL
            .into_iter()
            .map(|kind| ((rand::random::<u64>(), kind.id()), kind))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect()
    }
}
