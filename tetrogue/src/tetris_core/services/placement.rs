use crate::tetris_core::models::board::BoardService;
use crate::tetris_core::models::mino::MinoService;

/// Board と Mino にまたがるルール。
pub trait PlacementService {
    type Board: BoardService;
    type Mino: MinoService;

    /// ミノが盤面内に収まり、固定済みブロックと重ならないか。
    fn is_valid(board: &Self::Board, mino: &Self::Mino) -> bool;
    /// ミノを固定した盤面を返す。`is_valid` が真のときだけ呼ぶ。
    fn lock(board: Self::Board, mino: &Self::Mino) -> Self::Board;
    /// 着地するまで落としたミノを返す。盤面には固定しない。
    fn hard_drop(board: &Self::Board, mino: Self::Mino) -> Self::Mino;
}
