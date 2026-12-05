use bevy::prelude::Component;

/// 内部の待ち行列(次に出てくるミノ)の長さ。この数以上に保つ。
/// 画面に出す Next の数(`NextCount`)とは別のデータで、レリックやボスで変わる。
/// 表示数は `NEXT_LEN` 以下にする。古典ルールでは表示しないが、内部では補充する。
pub const NEXT_LEN: usize = 7;

/// 次に出てくる待ち行列のミノの印と順番(`0` が次に出るミノ)。`MinoKind` と同じ Entity に付ける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Queued {
    count: u32,
}

impl Queued {
    pub fn new(count: u32) -> Self {
        Self { count }
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    /// 先頭が出たあとの、1つ繰り上がった順番を返す。
    pub fn decrement(self) -> Self {
        Self {
            count: self.count.saturating_sub(1),
        }
    }
}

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

/// ミノの順番を7種1巡(`SevenBagSupply`)にする、能力の印(レリックの効果。定義と持っている1つにも付く)。`Player` にあるときだけ有効で、ないときは完全ランダム(`RandomSupply`)。
/// 待ち行列は戦闘ごとに作り直すので、変えた値は次の戦闘から効く。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SevenBag;

/// Next の表示を隠すデバフの効果(定義と発動中の1つに付く)。
/// 発動している間は、`NextCount` によらず、NEXT の枠も待ち行列のミノも表示しない(内部の待ち行列の補充・出現はそのまま)。
/// 効果を読む system は、定義を誤読しないように `With<ActiveDebuff>` で絞る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HideNext;

/// NEXT の枠の Entity の印。地、外枠、見出し(`Text2d`)を持つ。`NextCount` が 0 より大きく、`HideNext` が発動していないときだけ表示する。
#[derive(Component)]
pub struct NextPanel;
