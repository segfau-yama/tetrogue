use bevy::prelude::Component;

/// HUD に出す数値の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Score,
    Level,
    Lines,
}

/// 数値の文字(UI)。何の値かを持つ。値が変わったときだけ、文字を更新する。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatText(pub Stat);
