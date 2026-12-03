use super::CuiServices;
use crate::classic::cui_old::legacy::services::BevyPlacementService;
use crate::classic::cui_old::legacy::traits::PlacementService;
use crate::classic::cui_old::models::{CuiBoard, CuiMino};

impl PlacementService for CuiServices {
    type Board = CuiBoard;
    type Mino = CuiMino;

    fn is_valid(board: &CuiBoard, mino: &CuiMino) -> bool {
        BevyPlacementService::is_valid(board, mino)
    }

    fn lock(board: CuiBoard, mino: &CuiMino) -> CuiBoard {
        BevyPlacementService::lock(board.0, mino).into()
    }

    fn hard_drop(board: &CuiBoard, mino: CuiMino) -> CuiMino {
        BevyPlacementService::hard_drop(board, mino.0).into()
    }
}
