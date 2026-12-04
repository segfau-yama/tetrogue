use bevy::prelude::Component;

/// 得点板の Entity の印。戦闘ごとに作り(`DespawnOnExit(Battle)`)、`ScoreBoard` と、HUD(スコア・レベル・ライン数の文字)を持つ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scorer;

/// 得点の数字の文字(`Text2d`)。得点板が変わったとき、`score_system` が更新する。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreText;

/// レベルの数字の文字(`Text2d`)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelText;

/// 消したライン数の数字の文字(`Text2d`)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinesText;
