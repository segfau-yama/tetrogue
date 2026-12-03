use super::BevyCollisionService;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::Mino;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::game_over::GameOverService;

/// ゲームオーバーの判定。状態は持たない。
pub struct BevyGameOverService;

impl GameOverService for BevyGameOverService {
    type Mino = Mino;
    type Board = Board;

    fn check_block_out(mino: &Mino, board: &Board) -> bool {
        BevyCollisionService::check_collide(mino, board)
    }

    fn check_lock_out(mino: &Mino, board: &Board) -> bool {
        mino.cells()
            .iter()
            .all(|index| index.i < board.hidden_rows() as i32)
    }
}
