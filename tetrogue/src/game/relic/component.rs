use crate::game::shared::layout::{NORMAL_COLOR, text_font};
use bevy::prelude::*;

/// 獲得画面の項目の文字の大きさ。
const ITEM_FONT: f32 = 48.0;

/// 獲得画面で提示しているレリックの定義。`offer_system` が候補から選んで、画面の Entity に付ける。
/// 見本の Entity は作らず、定義の `Caption`・`Limit`・`Instances` を読む。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer(Entity);

impl Offer {
    pub fn new(definition: Entity) -> Self {
        Self(definition)
    }

    pub fn definition(&self) -> Entity {
        self.0
    }
}

/// 獲得画面の選択。選んでいる項目の番号(`RewardItem` の番号)を持つ。先頭は 0。タイトルの `Menu` と同じ形。
/// 共通化は、3つ目の画面(段階5cのカード選択など)が出てから考える。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RewardMenu {
    selected: usize,
}

impl RewardMenu {
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// 項目が `len` 個あるとき、1つ上の項目を選んだ値。先頭の上は末尾。
    pub fn up(self, len: usize) -> Self {
        self.step(len, len.saturating_sub(1))
    }

    /// 項目が `len` 個あるとき、1つ下の項目を選んだ値。末尾の下は先頭。
    pub fn down(self, len: usize) -> Self {
        self.step(len, 1)
    }

    fn step(self, len: usize, offset: usize) -> Self {
        Self {
            selected: (self.selected + offset) % len,
        }
    }
}

/// 獲得画面の項目の文字(UI)。並ぶ番号と、表示名を持つ。何をする項目かは、`Take`・`Skip` の印で見分ける。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewardItem {
    index: usize,
    label: &'static str,
}

impl RewardItem {
    pub fn new(index: usize, label: &'static str) -> Self {
        Self { index, label }
    }

    /// 項目の部品。`marker` は、何をする項目かの印(`Take`・`Skip`)。`margin` は上の余白。
    pub fn bundle(self, margin: f32, marker: impl Bundle) -> impl Bundle {
        (
            self,
            marker,
            Text::new(self.label),
            text_font(ITEM_FONT),
            TextColor(NORMAL_COLOR),
            TextShadow::default(),
            Node {
                margin: UiRect::top(Val::Px(margin)),
                ..default()
            },
        )
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn label(&self) -> &'static str {
        self.label
    }
}

/// 獲得画面の項目の印: 提示されたレリックを取る。決定されたとき、`Grant` を積む。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Take;

/// 獲得画面の項目の印: 取らずに次の階へ進む。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skip;

/// 戦闘の画面で、持っているレリックの略号を並べる行(`Text2d`)の印。戦闘ごとに作る(`DespawnOnExit(Battle)`)。持っていなければ作らない。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelicBar;
