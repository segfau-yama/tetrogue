use super::mino::CuiMinoKind;
use crate::adapter_bevy::core::models::mino::Mino;
use bevy::prelude::Component;
use std::fmt;

/// ホールド枠。hold 状態のミノを持つ(なければ空)。
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct CuiHold(pub Vec<Mino>);

impl From<Vec<Mino>> for CuiHold {
    fn from(minos: Vec<Mino>) -> Self {
        Self(minos)
    }
}

/// ホールド中のミノを1文字で表示する。空なら `-` を表示する。
impl fmt::Display for CuiHold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.first() {
            Some(mino) => write!(f, "{}", CuiMinoKind(mino.kind())),
            None => write!(f, "-"),
        }
    }
}
