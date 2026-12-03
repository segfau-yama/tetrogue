use crate::adapter_bevy::core::models::{board::Board, mino::Mino};
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use crate::adapter_bevy::gui::models::{GuiBoard, GuiMino, GuiRotationRule};
use std::marker::PhantomData;

/// `GuiRotationRule` の値に対応する、core の回転の service。
/// どのメソッドも、回転できなければ、受け取ったミノをそのまま返す。
pub trait RotationRuleService {
    const RULE: GuiRotationRule;

    fn rotate_cw(board: &Board, mino: Mino) -> Mino;
    fn rotate_ccw(board: &Board, mino: Mino) -> Mino;
    fn rotate_half(board: &Board, mino: Mino) -> Mino;
}

impl RotationRuleService for BevyNormalRotationService {
    const RULE: GuiRotationRule = GuiRotationRule::Normal;

    fn rotate_cw(board: &Board, mino: Mino) -> Mino {
        BevyNormalRotationService::rotate_cw(board, mino)
    }

    fn rotate_ccw(board: &Board, mino: Mino) -> Mino {
        BevyNormalRotationService::rotate_ccw(board, mino)
    }

    fn rotate_half(board: &Board, mino: Mino) -> Mino {
        BevyNormalRotationService::rotate_half(board, mino)
    }
}

impl RotationRuleService for BevySuperRotationService {
    const RULE: GuiRotationRule = GuiRotationRule::Super;

    fn rotate_cw(board: &Board, mino: Mino) -> Mino {
        BevySuperRotationService::rotate_cw(board, mino)
    }

    fn rotate_ccw(board: &Board, mino: Mino) -> Mino {
        BevySuperRotationService::rotate_ccw(board, mino)
    }

    fn rotate_half(board: &Board, mino: Mino) -> Mino {
        BevySuperRotationService::rotate_half(board, mino)
    }
}

/// 回転のルール `S` を、Gui の型で使えるようにした service。状態は持たない。
pub struct GuiRotationService<S>(PhantomData<S>);

impl<S: RotationRuleService> GuiRotationService<S> {
    pub fn rotate_cw(board: &GuiBoard, mino: GuiMino) -> GuiMino {
        S::rotate_cw(board, mino.0).into()
    }

    pub fn rotate_ccw(board: &GuiBoard, mino: GuiMino) -> GuiMino {
        S::rotate_ccw(board, mino.0).into()
    }

    pub fn rotate_half(board: &GuiBoard, mino: GuiMino) -> GuiMino {
        S::rotate_half(board, mino.0).into()
    }
}
