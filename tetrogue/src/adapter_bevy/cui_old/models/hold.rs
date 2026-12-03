use super::mino::CuiMinoKind;
use crate::adapter_bevy::cui_old::legacy::models::hold::Hold;
use bevy::prelude::Component;
use std::fmt;

/// ホールド枠。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuiHold(pub Hold);

impl From<Hold> for CuiHold {
    fn from(hold: Hold) -> Self {
        Self(hold)
    }
}

/// ホールド中のミノを1文字で表示する。空なら `-` を表示する。
impl fmt::Display for CuiHold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.kind {
            Some(kind) => write!(f, "{}", CuiMinoKind(kind)),
            None => write!(f, "-"),
        }
    }
}
