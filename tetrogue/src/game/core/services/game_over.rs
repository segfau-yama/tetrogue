use crate::game::core::models::board::Board;
use crate::game::core::models::mino::Mino;
use crate::game::core::services::collision::CollisionRule;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::game_over::GameOverService;

/// ゲームオーバーの判定。状態は持たない。
pub struct GameOverRule;

impl GameOverService for GameOverRule {
    type Mino = Mino;
    type Board = Board;

    fn check_block_out(mino: &Mino, board: &Board) -> bool {
        CollisionRule::check_collide(mino, board)
    }

    fn check_lock_out(mino: &Mino, board: &Board) -> bool {
        mino.cells()
            .iter()
            .all(|index| index.i < board.hidden_rows() as i32)
    }
}
