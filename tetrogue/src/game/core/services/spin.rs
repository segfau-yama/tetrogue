use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Index, Mino, MinoState};
use crate::game::core::services::collision::Collision;
use tetris_core::models::mino::MinoModel;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::spin::SpinService;

/// スピンの判定。状態は持たない。
pub struct Spin;

impl SpinService for Spin {
    type Mino = Mino;
    type Board = Board;

    fn check_spin(mino: &Mino, board: &Board) -> Option<Mino> {
        let raised = Mino::new(
            mino.kind(),
            Index {
                i: mino.index().i - 1,
                ..mino.index()
            },
            mino.direction(),
            mino.state(),
        );
        let is_spin = matches!(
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
        .all(|moved| Collision::check_collide(moved, board));
        is_spin.then_some(*mino)
    }
}
