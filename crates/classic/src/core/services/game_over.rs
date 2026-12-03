use super::BevyCollisionService;
use crate::core::models::board::Board;
use crate::core::models::mino::Mino;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::game_over::GameOverService;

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
