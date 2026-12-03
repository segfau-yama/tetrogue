use super::mino::CuiMinoKind;
use crate::adapter_bevy::cui_old::legacy::models::board::{Board, Cell};
use crate::adapter_bevy::cui_old::legacy::traits::BoardService;
use bevy::prelude::{Component, Deref};
use std::fmt;

/// 文字で表示できる盤面の1マス。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuiCell(pub Cell);

/// 空のマスは `.`、固定済みのミノは種類を表す1文字で表示する。
impl fmt::Display for CuiCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Cell::Empty => write!(f, "."),
            Cell::Mino(kind) => write!(f, "{}", CuiMinoKind(kind)),
        }
    }
}

/// 盤面。
#[derive(Component, Deref, Clone, Debug, PartialEq, Eq)]
pub struct CuiBoard(pub Board);

impl From<Board> for CuiBoard {
    fn from(board: Board) -> Self {
        Self(board)
    }
}

/// 隠し行を除いた各行を、マスを空白で区切って表示する。行は改行で区切り、末尾に改行は付けない。
/// 枠は付けない。
impl fmt::Display for CuiBoard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self
            .0
            .cells
            .iter()
            .skip(self.0.hidden_rows)
            .map(|line| {
                line.iter()
                    .map(|&cell| CuiCell(cell).to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n");
        write!(f, "{text}")
    }
}

impl BoardService for CuiBoard {
    fn clear_lines(self) -> Self {
        Self(self.0.clear_lines())
    }
}
