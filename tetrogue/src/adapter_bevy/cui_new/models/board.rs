use super::mino::CuiMinoKind;
use crate::adapter_bevy::core::models::board::{Board, GARBAGE};
use crate::adapter_bevy::core::models::mino::MinoKind;
use crate::tetris_core::models::board::BoardModel;
use bevy::prelude::{Component, Deref};
use num_complex::Complex;
use std::fmt;

/// 文字で表示できる盤面の1マス。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CuiCell {
    /// 空きマス。
    Empty,
    /// 固定済みのミノ。
    Mino(MinoKind),
    /// せり上がりのブロック。
    Garbage,
}

/// 盤面のセルの実部(0 は空き、`GARBAGE` はせり上がり、それ以外は `MinoKind::id`)から変換する。
/// 知らない値は、せり上がりと同じに扱う。
impl From<Complex<i32>> for CuiCell {
    fn from(cell: Complex<i32>) -> Self {
        match cell.re {
            0 => CuiCell::Empty,
            GARBAGE => CuiCell::Garbage,
            id => MinoKind::from_id(id).map_or(CuiCell::Garbage, CuiCell::Mino),
        }
    }
}

/// 空のマスは `.`、固定済みのミノは種類を表す1文字、せり上がりのブロックは `#` で表示する。
impl fmt::Display for CuiCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CuiCell::Empty => write!(f, "."),
            CuiCell::Mino(kind) => write!(f, "{}", CuiMinoKind(*kind)),
            CuiCell::Garbage => write!(f, "#"),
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
        let text = self.0.rows()[self.0.hidden_rows().min(self.0.rows().len())..]
            .iter()
            .map(|line| {
                line.iter()
                    .map(|&cell| CuiCell::from(cell).to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n");
        write!(f, "{text}")
    }
}

impl BoardModel for CuiBoard {
    type Board = CuiBoard;

    fn add_line(board: CuiBoard) -> CuiBoard {
        Self(Board::add_line(board.0))
    }

    fn clear_line(board: CuiBoard) -> CuiBoard {
        Self(Board::clear_line(board.0))
    }

    fn check_top_out(board: &CuiBoard) -> bool {
        Board::check_top_out(&board.0)
    }

    fn check_perfect_clear(board: &CuiBoard) -> bool {
        Board::check_perfect_clear(&board.0)
    }
}
