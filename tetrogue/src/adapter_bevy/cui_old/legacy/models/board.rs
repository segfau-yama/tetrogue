use super::mino::MinoKind;
use crate::adapter_bevy::cui_old::legacy::traits::BoardService;
use std::iter::repeat_n;

/// 盤面の1マス。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Empty,
    /// 固定済みのミノ。
    Mino(MinoKind),
}

/// 盤面。行 0 が上端で、上から `hidden_rows` 行は画面外。
/// `cells` を作り直すときは、どの行も長さを `width` に揃える。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub cells: Vec<Vec<Cell>>,
    pub width: usize,
    pub hidden_rows: usize,
}

impl Board {
    /// 空の盤面を作る。高さは `visible_rows + hidden_rows`。
    pub fn new(width: usize, visible_rows: usize, hidden_rows: usize) -> Self {
        assert!(width > 0, "盤面の幅は1以上にする");
        Self {
            cells: vec![vec![Cell::Empty; width]; visible_rows + hidden_rows],
            width,
            hidden_rows,
        }
    }
}

impl BoardService for Board {
    fn clear_lines(self) -> Self {
        let (remaining, full): (Vec<_>, Vec<_>) = self
            .cells
            .into_iter()
            .partition(|line| line.contains(&Cell::Empty));
        let cells = repeat_n(vec![Cell::Empty; self.width], full.len())
            .chain(remaining)
            .collect();
        Self { cells, ..self }
    }
}
