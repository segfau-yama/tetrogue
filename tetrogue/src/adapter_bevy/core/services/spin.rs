use super::BevyCollisionService;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoState};
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::spin::SpinService;

/// スピンの判定。状態は持たない。
pub struct BevySpinService;

impl SpinService for BevySpinService {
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
            <Mino as MinoModel>::left_shift(*mino),
            <Mino as MinoModel>::right_shift(*mino),
            <Mino as MinoModel>::soft_drop(*mino),
            raised,
        ]
        .iter()
        .all(|moved| BevyCollisionService::check_collide(moved, board))
    }
}
