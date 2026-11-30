use super::GuiServices;
use crate::adapter_bevy::core::services::BevySpawnService;
use crate::adapter_bevy::gui::models::{GuiBoard, GuiMino, GuiNext};
use crate::tetris_core::services::spawn::SpawnService;

impl SpawnService for GuiServices {
    type Board = GuiBoard;
    type Next = GuiNext;
    type Mino = GuiMino;

    fn fill_next(next: GuiNext) -> GuiNext {
        BevySpawnService::fill_next(next.0).into()
    }

    fn spawn(board: &GuiBoard, next: GuiNext) -> (GuiNext, GuiMino) {
        let (next, mino) = BevySpawnService::spawn(board, next.0);
        (next.into(), mino.into())
    }
}
