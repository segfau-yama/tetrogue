use crate::adapter_bevy::core::models::score_board::ScoreBoard;
use bevy::prelude::Component;

/// 得点板。得点・消去ライン数・REN・Back-to-Back など。将来、スピンの得点を上げる強化(値を持つ Component)を加えられるよう、ほかの状態とは分けて持つ。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiScore(pub ScoreBoard);

impl From<ScoreBoard> for GuiScore {
    fn from(score_board: ScoreBoard) -> Self {
        Self(score_board)
    }
}
