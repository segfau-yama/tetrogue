use crate::game::core::models::board::{Board, GARBAGE};
use num_complex::Complex;
use rand::Rng;
use std::iter::repeat_n;
use tetris_core::logic::board::BoardLogic;

/// 盤面の動き(せり上がり・ライン消去・判定)。状態は持たない。
pub struct BoardService;

impl BoardLogic for BoardService {
    type Board = Board;

    fn add_line(board: Board) -> Board {
        let width = board.width();
        let hole = rand::rng().random_range(0..width);
        let line = (0..width)
            .map(|j| {
                if j == hole {
                    Complex::ZERO
                } else {
                    Complex::new(GARBAGE, 0)
                }
            })
            .collect();
        let rows = board.rows().iter().skip(1).cloned().chain([line]).collect();
        board.with_rows(rows)
    }

    fn clear_line(board: Board) -> Board {
        let cleared = board.clear_rows();
        let (cleared_rows, remaining): (Vec<_>, Vec<_>) = board
            .rows()
            .iter()
            .enumerate()
            .partition(|(row, _)| cleared.contains(row));
        let rows = repeat_n(vec![Complex::ZERO; board.width()], cleared_rows.len())
            .chain(remaining.into_iter().map(|(_, line)| line.clone()))
            .collect();
        board.with_rows(rows)
    }

    fn check_top_out(board: &Board) -> bool {
        board
            .rows()
            .first()
            .is_some_and(|line| line.iter().any(|&cell| cell != Complex::ZERO))
    }

    fn check_perfect_clear(board: &Board) -> bool {
        board
            .rows()
            .iter()
            .all(|line| line.iter().all(|&cell| cell == Complex::ZERO))
    }
}
