use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 保存データの版。形式を変えるときに上げる。これより大きい版のセーブは、読まずに退避する(新しい版のゲームのセーブを壊さないため)。
pub const VERSION: u32 = 1;

/// プレイヤーの保存データ(`save.toml` の中身)。ランをまたいで残る。負けてもゴールドは残る。
/// フィールドは private。変更は、新しい値を返す `earn`・`reach`・`buy` で行う。項目が足りないセーブは、足りない項目を既定値で補って読む。
/// `relics` は、レリックの保存名(定義の `Name`)ごとの数。名前を確かめずにそのまま持つので、いまの定義にない名前も、読み書きで消えない(`restore_relics_system` が警告を出して飛ばす)。
/// 保存名を改名するときは、`VERSION` を上げて `migrated` で移行する。
#[derive(Resource, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    version: u32,
    /// ゴールドの累計。ショップで永続のレリックを買うのに使う。
    gold: u64,
    /// これまでに到達した最高の階。
    best_floor: u32,
    /// 永続のレリックの、保存名ごとの数(重ねられる)。ショップの `buy` が増やす。toml では最後に置く(表は値のあとに出す)。
    relics: BTreeMap<String, u32>,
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

    /// 永続のレリックの、保存名ごとの数。知らない名前も含む。
    pub fn relics(&self) -> &BTreeMap<String, u32> {
        &self.relics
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

    /// 永続のレリック `name`(保存名)の数。なければ 0。
    pub fn relic(&self, name: &str) -> u32 {
        self.relics.get(name).copied().unwrap_or(0)
    }

    /// 永続のレリック `name` を1つ買う。ゴールドが `price` に足りないか、持っている数がすでに `limit` 以上なら、何も変えず `None`。
    pub fn buy(self, name: &str, price: u64, limit: u32) -> Option<Self> {
        let owned = self.relic(name);
        if self.gold < price || owned >= limit {
            return None;
        }
        let mut relics = self.relics;
        relics.insert(name.to_string(), owned + 1);
        Some(Self {
            gold: self.gold - price,
            relics,
            ..self
        })
    }

    /// 階 `floor` に到達したことを記録する。最高の階だけが更新される。
    pub fn reach(self, floor: u32) -> Self {
        Self {
            best_floor: self.best_floor.max(floor),
            ..self
        }
    }
}
