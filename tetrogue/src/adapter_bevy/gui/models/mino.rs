use super::chain::GuiChain;
use super::hold::GuiHold;
use super::operation::GuiOperation;
use super::score::GuiScore;
use super::shift::GuiShift;
use super::soft_drop::GuiSoftDrop;
use super::stats::GuiStats;
use crate::adapter_bevy::core::models::mino::Mino;
use crate::tetris_core::models::mino::MinoService;
use bevy::prelude::{Component, Deref};

/// 操作中のミノ。付けると、空の `GuiHold`、初期状態の `GuiShift`・`GuiSoftDrop`・`GuiStats`・`GuiScore`・`GuiChain`・`GuiOperation` も付く。
#[derive(Component, Deref, Clone, Copy, Debug, PartialEq, Eq)]
#[require(
    GuiHold,
    GuiShift,
    GuiSoftDrop,
    GuiStats,
    GuiScore,
    GuiChain,
    GuiOperation
)]
pub struct GuiMino(pub Mino);

impl From<Mino> for GuiMino {
    fn from(mino: Mino) -> Self {
        Self(mino)
    }
}

impl GuiMino {
    /// ミノが占める最も低い行(`Index::i` の最大値)。
    pub fn lowest_row(&self) -> i32 {
        self.cells()
            .iter()
            .map(|cell| cell.i)
            .max()
            .unwrap_or(self.index.i)
    }
}

impl MinoService for GuiMino {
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
