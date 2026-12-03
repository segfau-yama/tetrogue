use super::BevyCollisionService;
use crate::adapter_bevy::core::models::board::Board;
use crate::adapter_bevy::core::models::mino::{Index, Mino, MinoState};
use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::tetris_core::models::board::BoardModel;
use crate::tetris_core::models::mino::MinoModel;
use crate::tetris_core::models::score_board::ScoreBoardModel;
use crate::tetris_core::services::collision::CollisionService;
use crate::tetris_core::services::placement::PlacementService;
use num_complex::Complex;

/// ミノの着地・固定・ライン消去を行う。状態は持たない。
pub struct BevyPlacementService;

impl PlacementService for BevyPlacementService {
    type Mino = Mino;
    type Board = Board;
    type ScoreBoard = ScoreBoard;

    fn ghost(mino: Mino, board: &Board) -> Mino {
        let lowered = <Mino as MinoModel>::fall(mino);
        if BevyCollisionService::check_collide(&lowered, board) {
            mino
        } else {
            Self::ghost(lowered, board)
        }
    }

    fn hard_drop(mino: Mino, board: &Board, score_board: ScoreBoard) -> (Mino, ScoreBoard) {
        let landed = Self::ghost(mino, board);
        let cells = (landed.index.i - mino.index.i).max(0) as u32;
        (
            <Mino as MinoModel>::lock_down(landed),
            <ScoreBoard as ScoreBoardModel>::add_hard_drop(score_board, cells),
        )
    }

    /// move 状態で回数が 0 のときだけ固定する。盤面の外にはみ出したセルは書き込まない。
    fn lock(mino: &Mino, board: Board) -> Option<Board> {
        if !matches!(mino.state, MinoState::Move { count: 0, .. }) {
            return None;
        }
        let locked = mino.cells();
        let cells = board
            .cells
            .into_iter()
            .zip(0..)
            .map(|(line, i)| {
                line.into_iter()
                    .zip(0..)
                    .map(|(old, j)| {
                        if locked.contains(&Index { i, j }) {
                            Complex::new(mino.kind.id(), 0)
                        } else {
                            old
                        }
                    })
                    .collect()
            })
            .collect();
        Some(Board { cells, ..board })
    }

    fn clear(board: Board, score_board: ScoreBoard, spin: bool) -> (Board, ScoreBoard) {
        let lines = board
            .cells
            .iter()
            .filter(|line| !line.contains(&Complex::ZERO))
            .count() as u32;
        let cleared = <Board as BoardModel>::clear_line(board);
        let recorded = ScoreBoard {
            last_lines: lines,
            spin,
            perfect_clear: <Board as BoardModel>::check_perfect_clear(&cleared),
            ..score_board
        };
        (
            cleared,
            <ScoreBoard as ScoreBoardModel>::add_clear(recorded),
        )
    }
}
