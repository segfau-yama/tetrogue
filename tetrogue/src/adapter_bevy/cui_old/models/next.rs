use super::mino::CuiMinoKind;
use crate::adapter_bevy::cui_old::legacy::models::next::Next;
use bevy::prelude::Component;

/// 次に出てくるミノの待ち行列。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct CuiNext(pub Next);

impl From<Next> for CuiNext {
    fn from(next: Next) -> Self {
        Self(next)
    }
}

impl CuiNext {
    /// 先頭から最大 `count` 個を、`I O T` のように空白で区切った文字で返す。
    pub fn preview(&self, count: usize) -> String {
        self.0
            .0
            .iter()
            .take(count)
            .map(|&kind| CuiMinoKind(kind).to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }
}
