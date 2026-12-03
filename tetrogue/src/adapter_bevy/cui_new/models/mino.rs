use super::hold::CuiHold;
use super::score_board::CuiScoreBoard;
use super::shift::CuiShift;
use super::soft_drop::CuiSoftDrop;
use crate::adapter_bevy::core::models::mino::{Mino, MinoKind};
use crate::tetris_core::models::mino::MinoModel;
use bevy::prelude::{Component, Deref};
use std::fmt;
use std::time::Duration;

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

/// 操作中のミノ。付けると、空の `CuiHold`、初期状態の `CuiScoreBoard`・`CuiShift`・`CuiSoftDrop` も付く。
#[derive(Component, Deref, Clone, Copy, Debug, PartialEq, Eq)]
#[require(CuiHold, CuiScoreBoard, CuiShift, CuiSoftDrop)]
pub struct CuiMino(pub Mino);

impl From<Mino> for CuiMino {
    fn from(mino: Mino) -> Self {
        Self(mino)
    }
}

impl MinoModel for CuiMino {
    type Mino = CuiMino;

    fn left_shift(mino: CuiMino) -> CuiMino {
        Self(Mino::left_shift(mino.0))
    }

    fn right_shift(mino: CuiMino) -> CuiMino {
        Self(Mino::right_shift(mino.0))
    }

    fn soft_drop(mino: CuiMino) -> CuiMino {
        Self(Mino::soft_drop(mino.0))
    }

    fn fall(mino: CuiMino) -> CuiMino {
        Self(Mino::fall(mino.0))
    }

    fn rotate_cw(mino: CuiMino) -> CuiMino {
        Self(Mino::rotate_cw(mino.0))
    }

    fn rotate_ccw(mino: CuiMino) -> CuiMino {
        Self(Mino::rotate_ccw(mino.0))
    }

    fn lock_down(mino: CuiMino) -> CuiMino {
        Self(Mino::lock_down(mino.0))
    }

    fn reset_lock_down(mino: CuiMino) -> CuiMino {
        Self(Mino::reset_lock_down(mino.0))
    }

    fn tick_lock_down(mino: CuiMino, delta: Duration) -> CuiMino {
        Self(Mino::tick_lock_down(mino.0, delta))
    }
}
