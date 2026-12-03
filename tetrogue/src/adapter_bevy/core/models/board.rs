use super::complex::Complex;
use super::mino::{Index, MinoKind};
use crate::tetris_core::models::board::BoardModel;
use rand::Rng;
use std::iter::repeat_n;

/// 盤面のセルの値(実数)。せり上がりのブロックは、ミノの種類とは別の値にする。
const GARBAGE: i32 = 8;

/// 盤面の1マスを見る型。盤面は、セルを実数(`Complex`)で持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Empty,
    /// 固定済みのミノ。
    Mino(MinoKind),
    /// せり上がりのブロック。
    Garbage,
}

impl From<Cell> for Complex {
    fn from(cell: Cell) -> Self {
        match cell {
            Cell::Empty => Complex::ZERO,
            Cell::Mino(kind) => Complex::real(kind.id()),
            Cell::Garbage => Complex::real(GARBAGE),
        }
    }
}

impl From<Complex> for Cell {
    fn from(cell: Complex) -> Self {
        match cell.re {
            0 => Cell::Empty,
            GARBAGE => Cell::Garbage,
            id => MinoKind::from_id(id).map_or(Cell::Garbage, Cell::Mino),
        }
    }
}

/// 盤面。行 0 が上端で、上から `hidden_rows` 行は画面外。
/// セルは実数で表す(0 が空き)。
/// `cells` を作り直すときは、どの行も長さを `width` に揃える。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub cells: Vec<Vec<Complex>>,
    pub width: usize,
    pub hidden_rows: usize,
    /// せり上がりで、ブロックが盤面の上端を超えたとき真。
    pub overflowed: bool,
}

impl Board {
    /// 空の盤面を作る。高さは `visible_rows + hidden_rows`。
    pub fn new(width: usize, visible_rows: usize, hidden_rows: usize) -> Self {
        assert!(width > 0, "盤面の幅は1以上にする");
        Self {
            cells: vec![vec![Complex::ZERO; width]; visible_rows + hidden_rows],
            width,
            hidden_rows,
            overflowed: false,
        }
    }

    /// `index` のセル。左右の壁・床・盤面の上端より上は、ブロックがあるものとして、0 でない実数を返す。
    pub fn at(&self, index: Index) -> Complex {
        usize::try_from(index.i)
            .ok()
            .zip(usize::try_from(index.j).ok())
            .and_then(|(i, j)| self.cells.get(i).and_then(|line| line.get(j)))
            .copied()
            .unwrap_or(Complex::real(GARBAGE))
    }

    /// `index` のセルを、表示用の `Cell` で返す。盤面の外は `Cell::Garbage`。
    pub fn cell(&self, index: Index) -> Cell {
        self.at(index).into()
    }
}

impl BoardModel for Board {
    type Board = Board;

    fn add_line(board: Board) -> Board {
        let overflowed = board.overflowed
            || board
                .cells
                .first()
                .is_some_and(|line| line.iter().any(|&cell| cell != Complex::ZERO));
        let hole = rand::rng().random_range(0..board.width);
        let line = (0..board.width)
            .map(|j| {
                if j == hole {
                    Complex::ZERO
                } else {
                    Complex::real(GARBAGE)
                }
            })
            .collect();
        let cells = board.cells.into_iter().skip(1).chain([line]).collect();
        Board {
            cells,
            overflowed,
            ..board
        }
    }

    fn clear_line(board: Board) -> Board {
        let (remaining, full): (Vec<_>, Vec<_>) = board
            .cells
            .into_iter()
            .partition(|line| line.contains(&Complex::ZERO));
        let cells = repeat_n(vec![Complex::ZERO; board.width], full.len())
            .chain(remaining)
            .collect();
        Board { cells, ..board }
    }

    fn check_top_out(board: &Board) -> bool {
        board.overflowed
    }

    fn check_perfect_clear(board: &Board) -> bool {
        board
            .cells
            .iter()
            .all(|line| line.iter().all(|&cell| cell == Complex::ZERO))
    }
}
