use crate::adapter_bevy::core::models::{board::Board, mino::Mino};
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiMino, CuiRotationRule};
use std::marker::PhantomData;

/// `CuiRotationRule` の値と、core の回転の service(`rotate_cw` / `rotate_ccw` / `rotate_half`)を対応させる。
/// 通常の回転は `tetris_core` のトレイトを実装しないので、この trait で揃える。
pub trait RotationRuleService {
    const RULE: CuiRotationRule;

    fn rotate_cw(board: &Board, mino: Mino) -> Mino;
    fn rotate_ccw(board: &Board, mino: Mino) -> Mino;
    fn rotate_half(board: &Board, mino: Mino) -> Mino;
}

impl RotationRuleService for BevyNormalRotationService {
    const RULE: CuiRotationRule = CuiRotationRule::Normal;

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
    const RULE: CuiRotationRule = CuiRotationRule::Super;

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

/// 回転のルール `S` を、Cui の型で使えるようにした service。状態は持たない。
/// 回転できなければ、受け取ったミノをそのまま返す。
pub struct CuiRotationService<S>(PhantomData<S>);

impl<S: RotationRuleService> CuiRotationService<S> {
    pub fn rotate_cw(board: &CuiBoard, mino: CuiMino) -> CuiMino {
        S::rotate_cw(board, mino.0).into()
    }

    pub fn rotate_ccw(board: &CuiBoard, mino: CuiMino) -> CuiMino {
        S::rotate_ccw(board, mino.0).into()
    }

    pub fn rotate_half(board: &CuiBoard, mino: CuiMino) -> CuiMino {
        S::rotate_half(board, mino.0).into()
    }
}
