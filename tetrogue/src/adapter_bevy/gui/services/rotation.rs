use crate::adapter_bevy::core::models::{board::Board, mino::Mino};
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use crate::adapter_bevy::gui::models::{GuiBoard, GuiMino, GuiRotationRule};
use crate::tetris_core::services::rotation::RotationService;
use std::marker::PhantomData;

/// `GuiRotationRule` の値に対応する、core の回転の service。
pub trait RotationRuleService: RotationService<Board = Board, Mino = Mino> {
    const RULE: GuiRotationRule;
}

impl RotationRuleService for BevyNormalRotationService {
    const RULE: GuiRotationRule = GuiRotationRule::Normal;
}

impl RotationRuleService for BevySuperRotationService {
    const RULE: GuiRotationRule = GuiRotationRule::Super;
}

/// 回転のルール `S` を、Gui の型で使えるようにした service。状態は持たない。
pub struct GuiRotationService<S>(PhantomData<S>);

impl<S: RotationService<Board = Board, Mino = Mino>> RotationService for GuiRotationService<S> {
    type Board = GuiBoard;
    type Mino = GuiMino;

    fn rotate_cw(board: &GuiBoard, mino: GuiMino) -> GuiMino {
        S::rotate_cw(board, mino.0).into()
    }

    fn rotate_ccw(board: &GuiBoard, mino: GuiMino) -> GuiMino {
        S::rotate_ccw(board, mino.0).into()
    }

    fn rotate_half(board: &GuiBoard, mino: GuiMino) -> GuiMino {
        S::rotate_half(board, mino.0).into()
    }
}
