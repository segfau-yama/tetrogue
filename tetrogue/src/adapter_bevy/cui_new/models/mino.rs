use super::hold::CuiHold;
use super::shift::CuiShift;
use super::soft_drop::CuiSoftDrop;
use crate::adapter_bevy::core::models::mino::{Mino, MinoKind};
use crate::tetris_core::models::mino::MinoService;
use bevy::prelude::{Component, Deref};
use std::fmt;

/// 文字で表示できるミノの種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuiMinoKind(pub MinoKind);

/// `I` や `T` のように、種類を表す1文字で表示する。
impl fmt::Display for CuiMinoKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self.0 {
            MinoKind::I => 'I',
            MinoKind::O => 'O',
            MinoKind::T => 'T',
            MinoKind::S => 'S',
            MinoKind::Z => 'Z',
            MinoKind::J => 'J',
            MinoKind::L => 'L',
        };
        write!(f, "{c}")
    }
}

/// 操作中のミノ。付けると、空の `CuiHold`、初期状態の `CuiShift`・`CuiSoftDrop` も付く。
#[derive(Component, Deref, Clone, Copy, Debug, PartialEq, Eq)]
#[require(CuiHold, CuiShift, CuiSoftDrop)]
pub struct CuiMino(pub Mino);

impl From<Mino> for CuiMino {
    fn from(mino: Mino) -> Self {
        Self(mino)
    }
}

impl CuiMino {
    /// ミノが占める最も低い行(`Index::i` の最大値)。
    pub fn lowest_row(&self) -> i32 {
        self.cells()
            .iter()
            .map(|cell| cell.i)
            .max()
            .unwrap_or(self.index.i)
    }
}

impl MinoService for CuiMino {
    fn shift_left(self) -> Self {
        Self(self.0.shift_left())
    }

    fn shift_right(self) -> Self {
        Self(self.0.shift_right())
    }

    fn rotate_cw(self) -> Self {
        Self(self.0.rotate_cw())
    }

    fn rotate_ccw(self) -> Self {
        Self(self.0.rotate_ccw())
    }

    fn rotate_half(self) -> Self {
        Self(self.0.rotate_half())
    }

    fn soft_drop(self) -> Self {
        Self(self.0.soft_drop())
    }
}
