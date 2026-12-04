use crate::game::core::models::board::Board;
use crate::game::core::models::mino::{Index, Mino, MinoState};
use crate::game::core::models::score_board::ScoreBoard;
use crate::game::core::services::collision::Collision;
use num_complex::Complex;
use tetris_core::models::board::BoardModel;
use tetris_core::models::mino::MinoModel;
use tetris_core::models::score_board::ScoreBoardModel;
use tetris_core::services::collision::CollisionService;
use tetris_core::services::placement::PlacementService;

/// ミノの着地・固定・ライン消去を行う。状態は持たない。
pub struct Placement;

impl PlacementService for Placement {
    type Mino = Mino;
    type Board = Board;
    type ScoreBoard = ScoreBoard;

    fn ghost(mino: Mino, board: &Board) -> Mino {
        let lowered = <Mino as MinoModel>::fall(mino);
        if Collision::check_collide(&lowered, board) {
            mino
        } else {
            Self::ghost(lowered, board)
        }
    }

    fn hard_drop(mino: Mino, board: &Board, score_board: ScoreBoard) -> (Mino, ScoreBoard) {
        let landed = Self::ghost(mino, board);
        let cells = (landed.index().i - mino.index().i).max(0) as u32;
        (
            <Mino as MinoModel>::lock_down(landed),
            <ScoreBoard as ScoreBoardModel>::add_hard_drop(score_board, cells),
        )
    }

    /// move 状態で回数が 0 のときだけ固定する。盤面の外にはみ出したセルは書き込まない。
    /// ミノが接地しているかは確かめない。固定の system が、接地(`fall` で衝突すること)を先に確かめてから呼ぶこと。
    /// 空中のミノは、回数が 0 でも固定してはならない。
    fn lock(mino: &Mino, board: Board) -> Option<Board> {
        if !matches!(mino.state(), MinoState::Move { count: 0, .. }) {
            return None;
        }
        let locked = mino.cells();
        let rows = board
            .rows()
            .iter()
            .zip(0..)
            .map(|(line, i)| {
                line.iter()
                    .zip(0..)
                    .map(|(&old, j)| {
                        if locked.contains(&Index { i, j }) {
                            Complex::new(mino.kind().id(), 0)
                        } else {
                            old
                        }
                    })
                    .collect()
            })
            .collect();
        Some(
            Board::from_rows(rows, board.hidden_rows())
                .with_clear_threshold(board.clear_threshold()),
        )
    }

    fn clear(board: Board, score_board: ScoreBoard, spin: Option<&Mino>) -> (Board, ScoreBoard) {
        let lines = board.clear_rows().len() as u32;
        let cleared = <Board as BoardModel>::clear_line(board);
        let recorded = ScoreBoard::new(
            score_board.score(),
            score_board.lines(),
            score_board.combo(),
            score_board.back_to_back(),
            lines,
            spin.map(Mino::kind),
            <Board as BoardModel>::check_perfect_clear(&cleared),
        )
        .with_table(
            score_board.line_points(),
            score_board.spin_points(),
            score_board.perfect_clear_points(),
            score_board.perfect_clear_b2b_quad_points(),
            score_board.combo_points(),
            score_board.b2b_percent(),
        );
        (
            cleared,
            <ScoreBoard as ScoreBoardModel>::add_clear(recorded),
        )
    }
}
