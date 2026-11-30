use super::GuiServices;
use crate::adapter_bevy::core::services::BevyHoldService;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiHold, GuiMino, GuiNext};
use crate::tetris_core::services::hold::HoldService;

impl HoldService for GuiServices {
    type Board = GuiBoard;
    type Hold = GuiHold;
    type Next = GuiNext;
    type Mino = GuiMino;

    fn hold(
        board: &GuiBoard,
        hold: GuiHold,
        next: GuiNext,
        mino: GuiMino,
    ) -> (GuiHold, GuiNext, GuiMino) {
        let (hold, next, mino) = BevyHoldService::hold(board, hold.0, next.0, mino.0);
        (hold.into(), next.into(), mino.into())
    }

    fn unlock_hold(hold: GuiHold) -> GuiHold {
        BevyHoldService::unlock_hold(hold.0).into()
    }
}
