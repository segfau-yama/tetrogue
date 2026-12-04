use crate::game::board::component::DefeatCause;
use bevy::prelude::Component;
use std::time::Duration;

/// 戦闘の上端の帯の Entity の印。戦闘ごとに作り(`DespawnOnExit(Battle)`)、FLOOR・LIFE・GOLD・ボスまでの階数の文字を子に持つ。
/// LIFE の文字だけは、ライフが変わるたびに書き換える(`LifeText`)。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Banner;

/// 帯の LIFE の文字の印。`Life` が変わると、`life_view_system` が書き換える。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifeText;

/// ラン開始時のライフ(仮の数値)。
pub const START_LIFE: u32 = 3;

/// 残りのライフ(ルールの値。`Player` に付き、ランの間ずっと残る。戦闘ごとには戻らない)。
/// ミス(`Defeated`)のたびに 1 減り、0 のときのミスでランが終わる。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Life(u32);

impl Life {
    pub fn new(life: u32) -> Self {
        Self(life)
    }

    pub fn get(&self) -> u32 {
        self.0
    }

    /// ミスで 1 減らした値(0 未満にはならない)。
    pub fn missed(self) -> Self {
        Self(self.0.saturating_sub(1))
    }
}

/// ボスが出る階の間隔。この倍数の階がボス。
pub const BOSS_EVERY: u32 = 10;

/// 1回のラン(プレイヤーの Entity が持つ)。階、倒した敵の数、合計スコア、プレイ時間、最大の REN、終わった原因を持つ。
/// 階が進む・ランが終わるときは、`won`・`lost` で新しい値を作る。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    /// いまの階(1から始まる)。
    floor: u32,
    /// 倒した敵の数。
    defeated_enemies: u32,
    /// 戦闘ごとのスコアの合計(敗北した戦闘のスコアも含む)。
    total_score: u64,
    /// このランで得たゴールド(累計は `Profile`)。
    gold_earned: u64,
    /// 直前に勝った戦闘で得たゴールド(獲得画面の見出しに出す)。
    last_gold: u64,
    /// 戦闘の経過時間の合計(止まっている間と、獲得画面は含まない)。
    play_time: Duration,
    /// このランでの最大の REN。
    max_ren: u32,
    /// ランが終わった原因。続いている間は `None`。
    cause: Option<DefeatCause>,
}

impl Default for Run {
    /// 新しいラン。1階から始める。
    fn default() -> Self {
        Self {
            floor: 1,
            defeated_enemies: 0,
            total_score: 0,
            gold_earned: 0,
            last_gold: 0,
            play_time: Duration::ZERO,
            max_ren: 0,
            cause: None,
        }
    }
}

impl Run {
    pub fn floor(&self) -> u32 {
        self.floor
    }

    pub fn defeated_enemies(&self) -> u32 {
        self.defeated_enemies
    }

    pub fn total_score(&self) -> u64 {
        self.total_score
    }

    pub fn gold_earned(&self) -> u64 {
        self.gold_earned
    }

    /// 直前に勝った戦闘で得たゴールド。
    pub fn last_gold(&self) -> u64 {
        self.last_gold
    }

    /// 戦闘の経過時間の合計。
    pub fn play_time(&self) -> Duration {
        self.play_time
    }

    /// このランでの最大の REN。
    pub fn max_ren(&self) -> u32 {
        self.max_ren
    }

    /// ランが終わった原因。続いている間は `None`。
    pub fn cause(&self) -> Option<DefeatCause> {
        self.cause
    }

    /// いまの階がボスの階なら真。
    pub fn is_boss(&self) -> bool {
        self.floor.is_multiple_of(BOSS_EVERY)
    }

    /// ボスの階までの階数。ボスの階では 0。
    pub fn floors_to_boss(&self) -> u32 {
        (BOSS_EVERY - self.floor % BOSS_EVERY) % BOSS_EVERY
    }

    /// 戦闘の記録を足す。`elapsed` は、その戦闘の経過時間、`max_ren` は、その戦闘での最大の REN。勝ち・負けの前に呼ぶ(`judge_system`)。
    pub fn record(self, elapsed: Duration, max_ren: u32) -> Self {
        Self {
            play_time: self.play_time.saturating_add(elapsed),
            max_ren: self.max_ren.max(max_ren),
            ..self
        }
    }

    /// 敵を倒して次の階へ進む。`score` は、その戦闘のスコア、`gold` は、倒して得たゴールド。
    pub fn won(self, score: u64, gold: u64) -> Self {
        Self {
            floor: self.floor.saturating_add(1),
            defeated_enemies: self.defeated_enemies.saturating_add(1),
            total_score: self.total_score.saturating_add(score),
            gold_earned: self.gold_earned.saturating_add(gold),
            last_gold: gold,
            ..self
        }
    }

    /// 敗北してランを終える。`score` は、その戦闘のスコア。
    pub fn lost(self, score: u64, cause: DefeatCause) -> Self {
        Self {
            total_score: self.total_score.saturating_add(score),
            cause: Some(cause),
            ..self
        }
    }
}

/// ラン終了画面の「ショップへ」の項目の印。決定すると、ショップへ進む。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToShop;

/// ラン終了画面の「タイトルへ」の項目の印。決定すると、タイトルへ戻る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToTitle;
