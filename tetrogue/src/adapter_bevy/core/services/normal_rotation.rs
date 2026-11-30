use super::BevyPlacementService;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::Mino;
use crate::tetris_core::models::mino::MinoService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::rotation::RotationService;

/// 回したミノを置けるならそれを、置けなければ元のミノを返す。
pub(super) fn rotate_or_keep(board: &Board, mino: Mino, rotated: Mino) -> Mino {
    if BevyPlacementService::is_valid(board, &rotated) {
        rotated
    } else {
        mino
    }
}

/// 通常の回転。壁蹴りはなく、その場で置けるときだけ回す。状態は持たない。
pub struct BevyNormalRotationService;

impl RotationService for BevyNormalRotationService {
    type Board = Board;
    type Mino = Mino;

    fn rotate_cw(board: &Board, mino: Mino) -> Mino {
        rotate_or_keep(board, mino, MinoService::rotate_cw(mino))
    }

    fn rotate_ccw(board: &Board, mino: Mino) -> Mino {
        rotate_or_keep(board, mino, MinoService::rotate_ccw(mino))
    }

    fn rotate_half(board: &Board, mino: Mino) -> Mino {
        rotate_or_keep(board, mino, MinoService::rotate_half(mino))
    }
}
