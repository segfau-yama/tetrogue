use crate::adapter_bevy::core::models::mino::{Mino, MinoState};
use crate::adapter_bevy::cui_new::models::{CuiHold, CuiMino, CuiNext};

/// 操作中のミノ、Next、Hold を、`SpawnService` / `HoldService` に渡す1つの配列にまとめる。
/// 操作中のミノがないとき(固定した直後)は `None` を渡す。
pub fn join(mino: Option<&CuiMino>, next: &CuiNext, hold: &CuiHold) -> Vec<Mino> {
    mino.map(|mino| mino.0)
        .into_iter()
        .chain(hold.0.iter().copied())
        .chain(next.0.iter().copied())
        .collect()
}

/// `join` の逆。配列を状態(move / next / hold)で分ける。順番は保つ。
pub fn split(minos: Vec<Mino>) -> (Option<CuiMino>, CuiNext, CuiHold) {
    let of = |state: MinoState| -> Vec<Mino> {
        minos
            .iter()
            .copied()
            .filter(|mino| mino.state == state)
            .collect()
    };
    (
        of(MinoState::Move).first().copied().map(CuiMino),
        CuiNext(of(MinoState::Next)),
        CuiHold(of(MinoState::Hold)),
    )
}
