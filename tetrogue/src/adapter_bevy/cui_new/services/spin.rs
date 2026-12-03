use super::CuiServices;
use crate::adapter_bevy::core::services::BevySpinService;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiMino};
use crate::tetris_core::services::spin::SpinService;

impl SpinService for CuiServices {
    type Mino = CuiMino;
    type Board = CuiBoard;

    fn check_spin(mino: &CuiMino, board: &CuiBoard) -> bool {
        BevySpinService::check_spin(mino, board)
    }
}
