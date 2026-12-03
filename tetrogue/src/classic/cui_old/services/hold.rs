use super::CuiServices;
use crate::classic::cui_old::legacy::services::BevyHoldService;
use crate::classic::cui_old::legacy::traits::HoldService;
use crate::classic::cui_old::models::{CuiBoard, CuiHold, CuiMino, CuiNext};

impl HoldService for CuiServices {
    type Board = CuiBoard;
    type Hold = CuiHold;
    type Next = CuiNext;
    type Mino = CuiMino;

    fn hold(
        board: &CuiBoard,
        hold: CuiHold,
        next: CuiNext,
        mino: CuiMino,
    ) -> (CuiHold, CuiNext, CuiMino) {
        let (hold, next, mino) = BevyHoldService::hold(board, hold.0, next.0, mino.0);
        (hold.into(), next.into(), mino.into())
    }

    fn unlock_hold(hold: CuiHold) -> CuiHold {
        BevyHoldService::unlock_hold(hold.0).into()
    }
}
