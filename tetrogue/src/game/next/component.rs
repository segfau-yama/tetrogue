use crate::game::core::services::spawn::random::NEXT_LEN;
use bevy::prelude::Component;

/// 画面に出す Next の数。内部の待ち行列の長さ(`NEXT_LEN`)とは別のデータで、レリックやボスで変わる。
/// 古典ルールは 0(表示しない)。`NEXT_LEN` を超える値は、作るときに `NEXT_LEN` に切り詰める。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NextVisible(usize);

impl NextVisible {
    pub fn new(count: usize) -> Self {
        Self(count.min(NEXT_LEN))
    }

    pub fn count(&self) -> usize {
        self.0
    }
}

/// NEXT の枠(地、外枠、見出し)。`NextVisible` が 0 より大きいときだけ表示する。
#[derive(Component)]
pub struct NextPanel;
