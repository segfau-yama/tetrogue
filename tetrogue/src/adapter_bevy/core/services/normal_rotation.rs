use super::BevyCollisionService;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::Mino;
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::services::collision::CollisionService;

/// 回したミノが接触しなければそれを、接触するなら元のミノを返す。
pub(super) fn rotate_or_keep(board: &Board, mino: Mino, rotated: Mino) -> Mino {
    if BevyCollisionService::check_collide(&rotated, board) {
        mino
    } else {
        rotated
    }
}

/// 通常の回転。壁蹴りはなく、その場で置けるときだけ回す。状態は持たない。
/// どのメソッドも、回転できなければ、受け取ったミノをそのまま返す。
/// `tetris_core` のトレイトは実装しない、具象だけの操作。
pub struct BevyNormalRotationService;

impl BevyNormalRotationService {
    pub fn rotate_cw(board: &Board, mino: Mino) -> Mino {
        rotate_or_keep(board, mino, <Mino as MinoModel>::rotate_cw(mino))
    }

    pub fn rotate_ccw(board: &Board, mino: Mino) -> Mino {
        rotate_or_keep(board, mino, <Mino as MinoModel>::rotate_ccw(mino))
    }

    pub fn rotate_half(board: &Board, mino: Mino) -> Mino {
        rotate_or_keep(board, mino, mino.rotate_half())
    }
}
