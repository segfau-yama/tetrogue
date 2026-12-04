//! ミノの供給のルール。規則ごとに型を分ける。古典ルールは `random`(完全ランダム)、`seven_bag` は7種1巡。
//! 補充の仕方(`fill_with`)は、供給の規則によらず同じなので、ここに置く。
use crate::game::core::models::mino::{Mino, MinoState};

pub mod random;
pub mod seven_bag;

/// 内部の待ち行列(next 状態のミノ)の長さ。この数以上に保つ。
/// 画面に出す Next の数(`NextVisible`)とは別のデータで、レリックやボスで変わる。
/// 表示数は `NEXT_LEN` 以下にする。古典ルールでは表示しないが、内部では補充する。
pub const NEXT_LEN: usize = 7;

/// next 状態のミノが `NEXT_LEN` 個未満なら、`supply` で作ったミノを、カウントを続けて後ろに足す。
pub fn fill_with(minos: Vec<Mino>, supply: fn() -> Vec<Mino>) -> Vec<Mino> {
    let waiting = minos
        .iter()
        .filter(|mino| matches!(mino.state(), MinoState::Next { .. }))
        .count() as u32;
    if waiting as usize >= NEXT_LEN {
        return minos;
    }
    let supplied = supply().into_iter().map(|mino| match mino.state() {
        MinoState::Next { count } => Mino::new(
            mino.kind(),
            mino.index(),
            mino.direction(),
            MinoState::Next {
                count: count + waiting,
            },
        ),
        _ => mino,
    });
    minos.into_iter().chain(supplied).collect()
}
