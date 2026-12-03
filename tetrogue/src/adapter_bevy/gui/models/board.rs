use crate::adapter_bevy::core::models::board::Board;
use crate::tetris_core::models::board::BoardModel;
use bevy::prelude::{Component, Deref};

/// 盤面。
#[derive(Component, Deref, Clone, Debug, PartialEq, Eq)]
pub struct GuiBoard(pub Board);

impl From<Board> for GuiBoard {
    fn from(board: Board) -> Self {
        Self(board)
    }
}

impl BoardModel for GuiBoard {
    type Board = GuiBoard;

    fn add_line(board: GuiBoard) -> GuiBoard {
        Self(<Board as BoardModel>::add_line(board.0))
    }

    fn clear_line(board: GuiBoard) -> GuiBoard {
        Self(<Board as BoardModel>::clear_line(board.0))
    }

    fn check_top_out(board: &GuiBoard) -> bool {
        <Board as BoardModel>::check_top_out(&board.0)
    }

    fn check_perfect_clear(board: &GuiBoard) -> bool {
        <Board as BoardModel>::check_perfect_clear(&board.0)
    }
}
