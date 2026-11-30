use crate::adapter_bevy::core::models::{board::Board, mino::Mino};
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiMino, CuiRotationRule};
use crate::tetris_core::services::rotation::RotationService;
use std::marker::PhantomData;

/// `CuiRotationRule` の値に対応する、core の回転の service。
pub trait RotationRuleService: RotationService<Board = Board, Mino = Mino> {
    const RULE: CuiRotationRule;
}

impl RotationRuleService for BevyNormalRotationService {
    const RULE: CuiRotationRule = CuiRotationRule::Normal;
}

impl RotationRuleService for BevySuperRotationService {
    const RULE: CuiRotationRule = CuiRotationRule::Super;
}

/// 回転のルール `S` を、Cui の型で使えるようにした service。状態は持たない。
pub struct CuiRotationService<S>(PhantomData<S>);

impl<S: RotationService<Board = Board, Mino = Mino>> RotationService for CuiRotationService<S> {
    type Board = CuiBoard;
    type Mino = CuiMino;

    fn rotate_cw(board: &CuiBoard, mino: CuiMino) -> CuiMino {
        S::rotate_cw(board, mino.0).into()
    }

    fn rotate_ccw(board: &CuiBoard, mino: CuiMino) -> CuiMino {
        S::rotate_ccw(board, mino.0).into()
    }

    fn rotate_half(board: &CuiBoard, mino: CuiMino) -> CuiMino {
        S::rotate_half(board, mino.0).into()
    }
}
