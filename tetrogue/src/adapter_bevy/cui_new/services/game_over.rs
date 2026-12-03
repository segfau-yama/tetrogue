use super::CuiServices;
use crate::adapter_bevy::core::services::BevyGameOverService;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiMino};
use crate::tetris_core::services::game_over::GameOverService;

impl GameOverService for CuiServices {
    type Mino = CuiMino;
    type Board = CuiBoard;

    fn check_block_out(mino: &CuiMino, board: &CuiBoard) -> bool {
        BevyGameOverService::check_block_out(mino, board)
    }

    fn check_lock_out(mino: &CuiMino, board: &CuiBoard) -> bool {
        BevyGameOverService::check_lock_out(mino, board)
    }
}
