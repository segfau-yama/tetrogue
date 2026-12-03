use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use crate::tetris_core::models::score_board::ScoreBoardModel;
use bevy::prelude::{Component, Deref};
use std::time::Duration;

/// 得点板。画面には表示しない。
#[derive(Component, Deref, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CuiScoreBoard(pub ScoreBoard);

impl From<ScoreBoard> for CuiScoreBoard {
    fn from(score_board: ScoreBoard) -> Self {
        Self(score_board)
    }
}

impl ScoreBoardModel for CuiScoreBoard {
    type ScoreBoard = CuiScoreBoard;

    fn add_clear(score_board: CuiScoreBoard) -> CuiScoreBoard {
        Self(ScoreBoard::add_clear(score_board.0))
    }

    fn add_soft_drop(score_board: CuiScoreBoard) -> CuiScoreBoard {
        Self(ScoreBoard::add_soft_drop(score_board.0))
    }

    fn add_hard_drop(score_board: CuiScoreBoard, cells: u32) -> CuiScoreBoard {
        Self(ScoreBoard::add_hard_drop(score_board.0, cells))
    }

    fn fall_interval(score_board: &CuiScoreBoard) -> Duration {
        ScoreBoard::fall_interval(&score_board.0)
    }
}
