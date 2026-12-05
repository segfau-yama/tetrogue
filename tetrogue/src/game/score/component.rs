use crate::game::core::models::mino::MinoKind;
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

/// 1つのミノの種類のスピンの点数を上げるカードの効果。ミノの種類と、1レベルごとに、そのスピンの点数が既定の何パーセント増えるかを持つ。
/// 定義(種類ごとに1つ。7つ)と、持っている1つ(`Player` の子。持っている数がレベル)のどちらにも付く。戦闘の開始時に、`spin_bonus_system` が点数表へ反映する。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpinBonus {
    kind: MinoKind,
    percent: u64,
}

/// コンボ(REN)の加点を上げるカードの効果。持ち方と値は `SpinBonus` と同じ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboBonus(u64);

/// Back-to-Back の倍率の上乗せ(150% のうちの 50 の部分)を上げるカードの効果。持ち方と値は `SpinBonus` と同じ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct B2bBonus(u64);

/// パーフェクトクリアの点数(通常と、Back-to-Back の 4 ライン消去)を上げるカードの効果。持ち方と値は `SpinBonus` と同じ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerfectClearBonus(u64);

/// 消去で入る点数全体(通常消去・スピン・REN・B2B・PC)の倍率を上げるカードの効果。1レベルごとに増えるパーセントを持つ。
/// 定義と持っている1つ(`Player` の子)のどちらにも付き、戦闘の開始時に `clear_bonus_system` が合算して点数表(`ScoreTable::clear_percent`)へ反映する。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClearBonus(u64);

impl SpinBonus {
    pub fn new(kind: MinoKind, percent_per_level: u64) -> Self {
        Self {
            kind,
            percent: percent_per_level,
        }
    }

    /// 強化するスピンのミノの種類。
    pub fn kind(&self) -> MinoKind {
        self.kind
    }

    /// 1レベルごとに増えるパーセント。
    pub fn percent(&self) -> u64 {
        self.percent
    }
}

impl ComboBonus {
    pub fn new(percent_per_level: u64) -> Self {
        Self(percent_per_level)
    }

    /// 1レベルごとに増えるパーセント。
    pub fn percent(&self) -> u64 {
        self.0
    }
}

impl B2bBonus {
    pub fn new(percent_per_level: u64) -> Self {
        Self(percent_per_level)
    }

    /// 1レベルごとに増えるパーセント。
    pub fn percent(&self) -> u64 {
        self.0
    }
}

impl PerfectClearBonus {
    pub fn new(percent_per_level: u64) -> Self {
        Self(percent_per_level)
    }

    /// 1レベルごとに増えるパーセント。
    pub fn percent(&self) -> u64 {
        self.0
    }
}

impl ClearBonus {
    pub fn new(percent_per_level: u64) -> Self {
        Self(percent_per_level)
    }

    /// 1レベルごとに増えるパーセント。
    pub fn percent(&self) -> u64 {
        self.0
    }
}
