use super::CuiServices;
use crate::adapter_bevy::core::services::BevySuperRotationService;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiMino};
use crate::tetris_core::services::rotation::RotationService;

/// 回転は、常に SRS(`BevySuperRotationService`)で行う。
/// 回転できなければ、受け取ったミノをそのまま返す。
impl RotationService for CuiServices {
    type Mino = CuiMino;
    type Board = CuiBoard;

    fn rotate_cw(mino: CuiMino, board: &CuiBoard) -> CuiMino {
        BevySuperRotationService::rotate_cw(mino.0, board).into()
    }

    fn rotate_ccw(mino: CuiMino, board: &CuiBoard) -> CuiMino {
        BevySuperRotationService::rotate_ccw(mino.0, board).into()
    }

    fn rotate_half(mino: CuiMino, board: &CuiBoard) -> CuiMino {
        BevySuperRotationService::rotate_half(mino.0, board).into()
    }
}
