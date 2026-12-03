use super::CuiServices;
use crate::adapter_bevy::core::services::BevyCollisionService;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiMino};
use crate::tetris_core::services::collision::CollisionService;

impl CollisionService for CuiServices {
    type Mino = CuiMino;
    type Board = CuiBoard;

    fn check_collide(mino: &CuiMino, board: &CuiBoard) -> bool {
        BevyCollisionService::check_collide(mino, board)
    }
}
