use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Index, Mino, MinoState};
use crate::game::core::services::collision::Collision;
use tetris_core::logic::mino::MinoLogic;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::spin::SpinService;

/// スピンの判定。状態は持たない。
pub struct Spin;

impl SpinService for Spin {
    type Mino = Mino;
    type Board = Board;

    fn check_spin(mino: &Mino, board: &Board) -> bool {
        let raised = Mino::new(
            mino.kind(),
            Index {
                i: mino.index().i - 1,
                ..mino.index()
            },
            mino.direction(),
            mino.state(),
        );
        matches!(
            mino.state(),
            MinoState::Move {
                last_rotation: Some(_),
                ..
            }
        ) && [
            <Mino as MinoLogic>::left_shift(*mino),
            <Mino as MinoLogic>::right_shift(*mino),
            <Mino as MinoLogic>::soft_drop(*mino),
            raised,
        ]
        .iter()
        .all(|moved| Collision::check_collide(moved, board))
    }
}
