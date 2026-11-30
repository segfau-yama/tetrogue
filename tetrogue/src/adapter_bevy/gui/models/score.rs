use crate::adapter_bevy::core::models::score::Score;
use bevy::prelude::Component;

/// スコア。将来、T-Spin の得点を上げる強化(値を持つ Component)を加えられるよう、ほかの状態とは分けて持つ。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiScore(pub Score);

impl From<Score> for GuiScore {
    fn from(score: Score) -> Self {
        Self(score)
    }
}
