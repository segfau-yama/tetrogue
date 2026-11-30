use super::GuiServices;
use crate::adapter_bevy::core::services::BevyPlacementService;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiMino};
use crate::tetris_core::services::placement::PlacementService;

impl PlacementService for GuiServices {
    type Board = GuiBoard;
    type Mino = GuiMino;

    fn is_valid(board: &GuiBoard, mino: &GuiMino) -> bool {
        BevyPlacementService::is_valid(board, mino)
    }

    fn lock(board: GuiBoard, mino: &GuiMino) -> GuiBoard {
        BevyPlacementService::lock(board.0, mino).into()
    }

    fn hard_drop(board: &GuiBoard, mino: GuiMino) -> GuiMino {
        BevyPlacementService::hard_drop(board, mino.0).into()
    }
}
