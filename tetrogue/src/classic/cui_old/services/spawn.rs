use super::CuiServices;
use crate::classic::cui_old::legacy::services::BevySpawnService;
use crate::classic::cui_old::legacy::traits::SpawnService;
use crate::classic::cui_old::models::{CuiBoard, CuiMino, CuiNext};

impl SpawnService for CuiServices {
    type Board = CuiBoard;
    type Next = CuiNext;
    type Mino = CuiMino;

    fn fill_next(next: CuiNext) -> CuiNext {
        BevySpawnService::fill_next(next.0).into()
    }

    fn spawn(board: &CuiBoard, next: CuiNext) -> (CuiNext, CuiMino) {
        let (next, mino) = BevySpawnService::spawn(board, next.0);
        (next.into(), mino.into())
    }
}
