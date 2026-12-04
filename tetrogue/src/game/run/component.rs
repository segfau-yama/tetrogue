use crate::game::board::component::DefeatCause;
use crate::game::save::component::Profile;
use crate::game::shared::config::{RelicConfig, RelicKind};
use bevy::prelude::{Component, Resource};
use std::collections::BTreeMap;

/// 戦闘の上端の帯の Entity の印。戦闘ごとに作り(`DespawnOnExit(Battle)`)、FLOOR・GOLD・ボスまでの階数の文字を子に持つ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Banner;

/// ボスが出る階の間隔。この倍数の階がボス。
pub const BOSS_EVERY: u32 = 10;

/// 1回のラン(プレイヤーの Entity が持つ)。階、倒した敵の数、合計スコア、終わった原因を持つ。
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

    /// 敵を倒して次の階へ進む。`score` は、その戦闘のスコア、`gold` は、倒して得たゴールド。
    pub fn won(self, score: u64, gold: u64) -> Self {
        Self {
            floor: self.floor.saturating_add(1),
            defeated_enemies: self.defeated_enemies.saturating_add(1),
            total_score: self.total_score.saturating_add(score),
            gold_earned: self.gold_earned.saturating_add(gold),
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

/// ラン中に持っているレリックの、種類ごとの数(永続のレリックを含む)。ラン単位の記録で、プレイヤーの Entity には持たせない。
/// ランの最初の戦闘で、永続のレリック(`Profile`)から作り直す(`relics_setup_system`)ので、ラン中に取ったものは、ランが終わると消える。
/// 戦闘の開始時に、これからルールの値(`Srs` の印、`LockDownRule` など)をまるごと作り直す(`relic` の `relic_apply_system`)。
/// フィールドは private。数は `count`、増やすのは新しい値を返す `add`。
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Relics(BTreeMap<RelicKind, u32>);

impl Relics {
    /// 永続のレリック(`Profile`)から作る。種類ごとの数は、上限(`RelicConfig::limit`)で切る(設定を変えたあとのセーブでも、上限を超えない)。
    pub fn permanent(profile: &Profile, config: &RelicConfig) -> Self {
        Self(
            RelicKind::ALL
                .into_iter()
                .map(|kind| (kind, profile.relic_count(kind).min(config.limit(kind))))
                .filter(|&(_, count)| count > 0)
                .collect(),
        )
    }

    /// `kind` を持っている数。持っていなければ 0。
    pub fn count(&self, kind: RelicKind) -> u32 {
        self.0.get(&kind).copied().unwrap_or(0)
    }

    /// `kind` を1つ増やした値。上限は確かめない(取れるのは `candidates` に出たものだけ)。
    #[allow(clippy::should_implement_trait)] // 持ち物の足し算ではなく、レリックを1つ取る操作の名前。
    pub fn add(self, kind: RelicKind) -> Self {
        let count = self.count(kind).saturating_add(1);
        Self(self.0.into_iter().chain([(kind, count)]).collect())
    }

    /// 取れるレリック(持っている数が、上限未満の種類)。`RelicKind::ALL` の順。重ねられないものは、持っていれば出ない。
    /// 勝ったあとの遷移(獲得画面を出すか)と、獲得画面の提示が、この1つを使う。
    pub fn candidates(&self, config: &RelicConfig) -> Vec<RelicKind> {
        RelicKind::ALL
            .into_iter()
            .filter(|&kind| self.count(kind) < config.limit(kind))
            .collect()
    }
}
