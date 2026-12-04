use crate::game::shared::layout::{FRAME_THICKNESS, NORMAL_COLOR, text_font};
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

    /// 外枠の4辺(中心、大きさ)。地の外側に、`FRAME_THICKNESS` の太さで囲む。中心は、地の中心からの相対。
    pub fn bars(&self) -> [(Vec2, Vec2); 4] {
        let t = FRAME_THICKNESS;
        let Vec2 { x, y } = self.size;
        [
            (Vec2::new(0.0, (y + t) / 2.0), Vec2::new(x + 2.0 * t, t)),
            (Vec2::new(0.0, -(y + t) / 2.0), Vec2::new(x + 2.0 * t, t)),
            (Vec2::new(-(x + t) / 2.0, 0.0), Vec2::new(t, y)),
            (Vec2::new((x + t) / 2.0, 0.0), Vec2::new(t, y)),
        ]
    }
}
