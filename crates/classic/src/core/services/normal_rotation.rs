use super::BevyCollisionService;
use crate::core::models::board::Board;
use crate::core::models::mino::Mino;
use tetris_core::models::mino::MinoModel;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::rotation::RotationService;

/// 通常の回転。壁蹴りはなく、その場で置けるときだけ回す。状態は持たない。
/// どのメソッドも、回転できなければ、受け取ったミノをそのまま返す。
pub struct BevyNormalRotationService;

impl RotationService for BevyNormalRotationService {
    type Mino = Mino;
    type Board = Board;

    fn rotate_cw(mino: Mino, board: &Board) -> Mino {
        let rotated = <Mino as MinoModel>::rotate_cw(mino);
        if BevyCollisionService::check_collide(&rotated, board) {
            mino
        } else {
            rotated
        }
    }

    fn rotate_ccw(mino: Mino, board: &Board) -> Mino {
        let rotated = <Mino as MinoModel>::rotate_ccw(mino);
        if BevyCollisionService::check_collide(&rotated, board) {
            mino
        } else {
            rotated
        }
    }

    fn rotate_half(mino: Mino, board: &Board) -> Mino {
        let rotated = <Mino as MinoModel>::rotate_cw(<Mino as MinoModel>::rotate_cw(mino));
        if BevyCollisionService::check_collide(&rotated, board) {
            mino
        } else {
            rotated
        }
    }
}
