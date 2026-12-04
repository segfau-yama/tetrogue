use crate::game::shared::config::RelicKind;
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 保存データの版。形式を変えるときに上げる。これより大きい版のセーブは、読まずに退避する(新しい版のゲームのセーブを壊さないため)。
pub const VERSION: u32 = 1;

/// プレイヤーの保存データ(`save.toml` の中身)。ランをまたいで残る。負けてもゴールドは残る。
/// フィールドは private。変更は、新しい値を返す `earn`・`reach` で行う。項目が足りないセーブは、足りない項目を既定値で補って読む。
/// `relics`(永続のレリックの種類ごとの数)の種類を消す・改名するときは、`VERSION` を上げて `migrated` で移行する(`RelicKind` の注意を参照)。
#[derive(Resource, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    version: u32,
    /// ゴールドの累計。ショップ(段階5d)で永続のレリックに使う。
    gold: u64,
    /// これまでに到達した最高の階。
    best_floor: u32,
    /// 永続のレリックの、種類ごとの数(重ねられる)。ショップ(段階5d)が増やす。段階5b-2では読むだけ。toml では最後に置く(表は値のあとに出す)。
    relics: BTreeMap<RelicKind, u32>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            version: VERSION,
            gold: 0,
            best_floor: 0,
            relics: BTreeMap::new(),
        }
    }
}

impl Profile {
    pub fn version(&self) -> u32 {
        self.version
    }

    pub fn gold(&self) -> u64 {
        self.gold
    }

    pub fn best_floor(&self) -> u32 {
        self.best_floor
    }

    /// 永続の `kind` のレリックの数。持っていなければ 0。
    pub fn relic_count(&self, kind: RelicKind) -> u32 {
        self.relics.get(&kind).copied().unwrap_or(0)
    }

    /// 版を今の版(`VERSION`)にそろえる。セーブを読めたとき、`load` が毎回呼ぶ(版がそろっていても。移行の場所はそこだけ)。
    pub fn migrated(self) -> Self {
        Self {
            version: VERSION,
            ..self
        }
    }

    /// ゴールドを `amount` 増やす。あふれたら、最大で止める。
    pub fn earn(self, amount: u64) -> Self {
        Self {
            gold: self.gold.saturating_add(amount),
            ..self
        }
    }

    /// 階 `floor` に到達したことを記録する。最高の階だけが更新される。
    pub fn reach(self, floor: u32) -> Self {
        Self {
            best_floor: self.best_floor.max(floor),
            ..self
        }
    }
}
