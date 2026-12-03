use super::mino::CuiMinoKind;
use crate::adapter_bevy::core::models::mino::Mino;
use bevy::prelude::Component;

/// 次に出てくるミノの待ち行列。next 状態のミノを、出る順に持つ。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct CuiNext(pub Vec<Mino>);

impl From<Vec<Mino>> for CuiNext {
    fn from(minos: Vec<Mino>) -> Self {
        Self(minos)
    }
}

impl CuiNext {
    /// 先頭から最大 `count` 個を、`I O T` のように空白で区切った文字で返す。
    pub fn preview(&self, count: usize) -> String {
        self.0
            .iter()
            .take(count)
            .map(|mino| CuiMinoKind(mino.kind()).to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }
}
