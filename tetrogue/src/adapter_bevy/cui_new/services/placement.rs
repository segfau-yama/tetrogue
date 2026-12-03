use super::CuiServices;
use crate::adapter_bevy::core::services::BevyPlacementService;
use crate::adapter_bevy::cui_new::models::{CuiBoard, CuiMino, CuiScoreBoard};
use crate::tetris_core::services::placement::PlacementService;

impl PlacementService for CuiServices {
    type Mino = CuiMino;
    type Board = CuiBoard;
    type ScoreBoard = CuiScoreBoard;

    fn ghost(mino: CuiMino, board: &CuiBoard) -> CuiMino {
        BevyPlacementService::ghost(mino.0, board).into()
    }

    fn hard_drop(
        mino: CuiMino,
        board: &CuiBoard,
        score_board: CuiScoreBoard,
    ) -> (CuiMino, CuiScoreBoard) {
        let (mino, score_board) = BevyPlacementService::hard_drop(mino.0, board, score_board.0);
        (mino.into(), score_board.into())
    }

    fn lock(mino: &CuiMino, board: CuiBoard) -> Option<CuiBoard> {
        BevyPlacementService::lock(mino, board.0).map(CuiBoard::from)
    }

    fn clear(
        board: CuiBoard,
        score_board: CuiScoreBoard,
        spin: bool,
    ) -> (CuiBoard, CuiScoreBoard) {
        let (board, score_board) = BevyPlacementService::clear(board.0, score_board.0, spin);
        (board.into(), score_board.into())
    }
}
