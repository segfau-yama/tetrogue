use crate::game::shared::config::RelicKind;
use bevy::prelude::Component;

/// 獲得画面で提示しているレリック。`offer_system` が候補から選んで、画面の Entity に付ける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer(RelicKind);

impl Offer {
    pub fn new(kind: RelicKind) -> Self {
        Self(kind)
    }

    pub fn kind(&self) -> RelicKind {
        self.0
    }
}

/// 獲得画面の項目。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Decision {
    /// 提示されたレリックを取る。
    #[default]
    Take,
    /// 取らずに次の階へ進む。
    Skip,
}

impl Decision {
    /// 画面に出す順。
    pub const ALL: [Decision; 2] = [Decision::Take, Decision::Skip];
}

/// 獲得画面の選択。選んでいる項目を持つ。先頭は「取る」。タイトルの `Menu` と同じ形。
/// 共通化は、3つ目の画面(段階5cのカード選択など)が出てから考える。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RewardMenu {
    selected: Decision,
}

impl RewardMenu {
    pub fn selected(&self) -> Decision {
        self.selected
    }

    /// 1つ上の項目を選ぶ。先頭の上は末尾。
    pub fn up(self) -> Self {
        self.step(Decision::ALL.len() - 1)
    }

    /// 1つ下の項目を選ぶ。末尾の下は先頭。
    pub fn down(self) -> Self {
        self.step(1)
    }

    fn step(self, offset: usize) -> Self {
        let index = Decision::ALL
            .iter()
            .position(|&decision| decision == self.selected)
            .unwrap_or(0);
        Self {
            selected: Decision::ALL[(index + offset) % Decision::ALL.len()],
        }
    }
}

/// 獲得画面の項目の文字(UI)。どの項目かを持つ。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewardItem(pub Decision);
