use bevy::prelude::Component;

/// 得点板の Entity の印。戦闘ごとに作り(`DespawnOnExit(Battle)`)、`ScoreBoard` と、HUD(スコア・レベル・ライン数の文字)を持つ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scorer;

/// HUD に出す数値の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Score,
    Level,
    Lines,
}

/// 数値の文字(`Text2d`)。何の値かを持つ。値が変わったときだけ、文字を更新する。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatText(pub Stat);
