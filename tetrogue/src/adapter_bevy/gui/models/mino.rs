use super::hold::GuiHold;
use super::score::GuiScore;
use super::shift::GuiShift;
use super::soft_drop::GuiSoftDrop;
use super::stats::GuiStats;
use crate::adapter_bevy::core::models::mino::Mino;
use crate::tetris_core::models::mino::MinoModel;
use bevy::prelude::{Component, Deref};

/// 操作中のミノ(`MinoState::Move`)。付けると、空の `GuiHold`、初期状態の `GuiShift`・`GuiSoftDrop`・`GuiStats`・`GuiScore` も付く。
#[derive(Component, Deref, Clone, Copy, Debug, PartialEq, Eq)]
#[require(GuiHold, GuiShift, GuiSoftDrop, GuiStats, GuiScore)]
pub struct GuiMino(pub Mino);

impl From<Mino> for GuiMino {
    fn from(mino: Mino) -> Self {
        Self(mino)
    }
}

impl MinoModel for GuiMino {
    type Mino = GuiMino;

    fn left_shift(mino: GuiMino) -> GuiMino {
        Self(<Mino as MinoModel>::left_shift(mino.0))
    }

    fn right_shift(mino: GuiMino) -> GuiMino {
        Self(<Mino as MinoModel>::right_shift(mino.0))
    }

    fn soft_drop(mino: GuiMino) -> GuiMino {
        Self(<Mino as MinoModel>::soft_drop(mino.0))
    }

    fn fall(mino: GuiMino) -> GuiMino {
        Self(<Mino as MinoModel>::fall(mino.0))
    }

    fn rotate_cw(mino: GuiMino) -> GuiMino {
        Self(<Mino as MinoModel>::rotate_cw(mino.0))
    }

    fn rotate_ccw(mino: GuiMino) -> GuiMino {
        Self(<Mino as MinoModel>::rotate_ccw(mino.0))
    }

    fn lock_down(mino: GuiMino) -> GuiMino {
        Self(<Mino as MinoModel>::lock_down(mino.0))
    }

    fn reset_lock_down(mino: GuiMino) -> GuiMino {
        Self(<Mino as MinoModel>::reset_lock_down(mino.0))
    }
}
