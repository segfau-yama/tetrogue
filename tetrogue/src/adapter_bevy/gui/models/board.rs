use crate::adapter_bevy::core::models::board::Board;
use crate::tetris_core::models::board::BoardService;
use bevy::prelude::{Component, Deref};

/// 盤面。
#[derive(Component, Deref, Clone, Debug, PartialEq, Eq)]
pub struct GuiBoard(pub Board);

impl From<Board> for GuiBoard {
    fn from(board: Board) -> Self {
        Self(board)
    }
}

impl BoardService for GuiBoard {
    fn clear_lines(self) -> Self {
        Self(self.0.clear_lines())
    }
}
