use crate::game::core::models::board::Board;
use crate::game::core::models::mino::Mino;
use crate::game::core::services::collision::CollisionRule;
use tetris_core::models::mino::MinoModel;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::rotation::RotationService;

/// 通常の回転。壁蹴りはなく、その場で置けるときだけ回す。状態は持たない。
/// どのメソッドも、回転できなければ、受け取ったミノをそのまま返す。
pub struct NormalRotation;

impl RotationService for NormalRotation {
    type Mino = Mino;
    type Board = Board;

    fn rotate_cw(mino: Mino, board: &Board) -> Mino {
        let rotated = <Mino as MinoModel>::rotate_cw(mino);
        if CollisionRule::check_collide(&rotated, board) {
            mino
        } else {
            rotated
        }
    }

    fn rotate_ccw(mino: Mino, board: &Board) -> Mino {
        let rotated = <Mino as MinoModel>::rotate_ccw(mino);
        if CollisionRule::check_collide(&rotated, board) {
            mino
        } else {
            rotated
        }
    }

    fn rotate_half(mino: Mino, board: &Board) -> Mino {
        let rotated = <Mino as MinoModel>::rotate_cw(<Mino as MinoModel>::rotate_cw(mino));
        if CollisionRule::check_collide(&rotated, board) {
            mino
        } else {
            rotated
        }
    }
}
