use crate::game::shared::layout::{NORMAL_COLOR, text_font};
use bevy::prelude::*;

/// 全画面の UI の印。全画面・縦並び・中央の `Node` を必須にする(タイトル、獲得画面、ラン終了画面)。
/// 子の文字は、行の間隔(`ROW_GAP`)で縦に並ぶ。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(Node = Screen::node())]
pub struct Screen;

impl Screen {
    /// 子の行の間隔。
    pub const ROW_GAP: f32 = 18.0;

    fn node() -> Node {
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(Self::ROW_GAP),
            ..default()
        }
    }
}

/// メニュー(縦に並ぶ項目から1つ選ぶ)。項目(`MenuItem`)を子に持つ Entity に付ける。選んでいる項目の番号と、項目の数を持つ。先頭から始まる。
/// どの項目で何をするかは、項目に付けた印の Component で決める(番号では決めない)。描くのは `menu_view_system`。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Menu {
    selected: usize,
    count: usize,
}

impl Menu {
    /// 項目が `count` 個のメニュー。0 個は `assert!` で拒否する。
    pub fn new(count: usize) -> Self {
        assert!(count > 0, "メニューには項目が要る");
        Self { selected: 0, count }
    }

    /// 選んでいる項目の番号。
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// `item` が選ばれているか。
    pub fn selects(&self, item: &MenuItem) -> bool {
        item.index == self.selected
    }

    /// 1つ上の項目を選ぶ。先頭の上は末尾。
    pub fn up(self) -> Self {
        self.step(self.count - 1)
    }

    /// 1つ下の項目を選ぶ。末尾の下は先頭。
    pub fn down(self) -> Self {
        self.step(1)
    }

    fn step(self, offset: usize) -> Self {
        Self {
            selected: (self.selected + offset) % self.count,
            ..self
        }
    }
}

/// メニューの項目の文字(UI)。メニューの番号とラベルを持つ。文字と色は `menu_view_system` が決める(選んでいれば「> 」と選択色)。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[require(Text, TextFont = text_font(MenuItem::FONT), TextColor = TextColor(NORMAL_COLOR))]
pub struct MenuItem {
    index: usize,
    label: String,
}

impl MenuItem {
    /// 項目の文字の大きさ。
    pub const FONT: f32 = 48.0;

    pub fn new(index: usize, label: impl Into<String>) -> Self {
        Self {
            index,
            label: label.into(),
        }
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}
