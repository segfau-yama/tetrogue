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

/// メニュー(縦に並ぶ項目から1つ選ぶ)。項目(`MenuItem`)だけを子に持つ Entity に付ける。選んでいる項目の位置(子の順。先頭から始まる)を持つ。項目の数は、子の数。
/// どの項目で何をするかは、項目に付けた印の Component で決める(位置では決めない)。動かすのは `menu_input_system`、描くのは `menu_view_system`。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(Node = Menu::node())]
pub struct Menu {
    selected: usize,
}

impl Menu {
    fn node() -> Node {
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(Screen::ROW_GAP),
            ..default()
        }
    }

    /// 選んでいる項目の位置(子の順)。
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// 選んでいる項目の Entity。`children` は、このメニューの子。
    pub fn chosen(&self, children: &Children) -> Option<Entity> {
        children.get(self.selected).copied()
    }

    /// 項目が `count` 個あるとき(`count` は 1 以上)、1つ上の項目を選ぶ。先頭の上は末尾。
    pub fn up(self, count: usize) -> Self {
        self.step(count, count - 1)
    }

    /// 項目が `count` 個あるとき、1つ下の項目を選ぶ。末尾の下は先頭。
    pub fn down(self, count: usize) -> Self {
        self.step(count, 1)
    }

    fn step(self, count: usize, offset: usize) -> Self {
        Self {
            selected: (self.selected + offset) % count,
        }
    }
}

/// メニューの項目の文字(UI)。ラベルを持つ。文字と色は `menu_view_system` が決める(選んでいれば「> 」と選択色)。`Menu` の子にする。
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[require(Text, TextFont = text_font(MenuItem::FONT), TextColor = TextColor(NORMAL_COLOR))]
pub struct MenuItem {
    label: String,
}

impl MenuItem {
    /// 項目の文字の大きさ。
    pub const FONT: f32 = 48.0;

    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

/// 横のゲージ(バーの中身)。左から満ちる。全体の大きさと、満ち具合(0〜1)を持つ。スプライトと位置は `gauge_view_system` が決める。
/// 色は、付ける側がスプライトで決める。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Gauge {
    size: Vec2,
    fraction: f32,
}

impl Gauge {
    /// 全体の大きさが `size` の、空のゲージ。
    pub fn new(size: Vec2) -> Self {
        Self {
            size,
            fraction: 0.0,
        }
    }

    /// 満ち具合を `fraction` にしたゲージ。0〜1 に丸める。
    pub fn with_fraction(self, fraction: f32) -> Self {
        Self {
            fraction: fraction.clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn fraction(&self) -> f32 {
        self.fraction
    }

    /// 満ちている部分の大きさ。
    pub fn filled(&self) -> Vec2 {
        Vec2::new(self.size.x * self.fraction, self.size.y)
    }

    /// 満ちている部分の中心の x。ゲージの中心からの相対で、左端にそろえる。
    pub fn center_x(&self) -> f32 {
        (self.filled().x - self.size.x) / 2.0
    }
}

/// 枠つきの地(パネル)。付けると、地のスプライト(`PANEL_COLOR`)と、外側を囲む4辺の枠(子。`FRAME_COLOR`)が付く(`frame_view_system`)。
/// 位置(`Transform`)は、付ける側が決める。`size` は、枠の内側(地)の大きさ。
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    size: Vec2,
}

impl Frame {
    pub fn new(size: Vec2) -> Self {
        Self { size }
    }

    pub fn size(&self) -> Vec2 {
        self.size
    }
}
