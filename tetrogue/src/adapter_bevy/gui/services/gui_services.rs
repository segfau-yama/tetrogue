use crate::adapter_bevy::core::services::{
    BevyCollisionService, BevyGameOverService, BevyPlacementService, BevySpinService,
};
use crate::adapter_bevy::gui::models::{GuiBoard, GuiMino, GuiScore};
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::game_over::GameOverService;
use crate::tetris_core::services::placement::PlacementService;
use crate::tetris_core::services::spin::SpinService;

/// 回転以外の `tetris_core::services` のトレイトを、Gui の型でまとめて実装する型。状態は持たない。
/// Next / Hold を分けて持つ Gui の型に合わせた、ホールドと出現の操作は、別の `impl` にある。
pub struct GuiServices;

impl GuiServices {
    /// `mino` が盤面に置けるか(接触しないか)。
    pub fn is_valid(board: &GuiBoard, mino: &GuiMino) -> bool {
        !Self::check_collide(mino, board)
    }
}

impl CollisionService for GuiServices {
    type Mino = GuiMino;
    type Board = GuiBoard;

    fn check_collide(mino: &GuiMino, board: &GuiBoard) -> bool {
        BevyCollisionService::check_collide(&mino.0, &board.0)
    }
}

impl PlacementService for GuiServices {
    type Mino = GuiMino;
    type Board = GuiBoard;
    type ScoreBoard = GuiScore;

    fn ghost(mino: GuiMino, board: &GuiBoard) -> GuiMino {
        BevyPlacementService::ghost(mino.0, &board.0).into()
    }

    fn hard_drop(mino: GuiMino, board: &GuiBoard, score: GuiScore) -> (GuiMino, GuiScore) {
        let (mino, score) = BevyPlacementService::hard_drop(mino.0, &board.0, score.0);
        (mino.into(), score.into())
    }

    fn lock(mino: &GuiMino, board: GuiBoard) -> Option<GuiBoard> {
        BevyPlacementService::lock(&mino.0, board.0).map(GuiBoard)
    }

    fn clear(board: GuiBoard, score: GuiScore, spin: bool) -> (GuiBoard, GuiScore) {
        let (board, score) = BevyPlacementService::clear(board.0, score.0, spin);
        (board.into(), score.into())
    }
}

impl SpinService for GuiServices {
    type Mino = GuiMino;
    type Board = GuiBoard;

    fn check_spin(mino: &GuiMino, board: &GuiBoard) -> bool {
        BevySpinService::check_spin(&mino.0, &board.0)
    }
}

impl GameOverService for GuiServices {
    type Mino = GuiMino;
    type Board = GuiBoard;

    fn check_block_out(mino: &GuiMino, board: &GuiBoard) -> bool {
        BevyGameOverService::check_block_out(&mino.0, &board.0)
    }

    fn check_lock_out(mino: &GuiMino, board: &GuiBoard) -> bool {
        BevyGameOverService::check_lock_out(&mino.0, &board.0)
    }
}
