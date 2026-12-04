use crate::game::core::services::spawn::NEXT_LEN;
use bevy::prelude::Component;

/// 画面に出す Next の数。内部の待ち行列の長さ(`NEXT_LEN`)とは別のデータで、レリックやボスで変わる。
/// 古典ルールは 0(表示しない)。`NEXT_LEN` を超える値は、作るときに `NEXT_LEN` に切り詰める。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NextCount(usize);

impl NextCount {
    pub fn new(count: usize) -> Self {
        Self(count.min(NEXT_LEN))
    }

    pub fn count(&self) -> usize {
        self.0
    }
}

/// Next を重ねられる上限。内部の待ち行列の長さ(`NEXT_LEN`)以下にする。
pub const NEXT_LIMIT: u32 = 6;
const _: () = assert!(NEXT_LIMIT as usize <= NEXT_LEN);

/// Next の表示のレリックの効果(1つ分。印)。`Player` の子にいくつあるかを、`next_count_system` が数えて、`Player` の `NextCount` にする。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Next;

/// ミノの順番を7種1巡(`SevenBagSpawn`)にする、能力の印(レリックの効果。定義と持っている1つにも付く)。`Player` にあるときだけ有効で、ないときは完全ランダム(`RandomSpawn`)。
/// 待ち行列は戦闘ごとに作り直すので、変えた値は次の戦闘から効く。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SevenBag;

/// NEXT の枠の Entity の印。地、外枠、見出し(`Text2d`)を持つ。`NextCount` が 0 より大きいときだけ表示する。
#[derive(Component)]
pub struct NextPanel;
