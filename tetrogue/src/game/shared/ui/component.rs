use crate::game::shared::layout::{FRAME_COLOR, FRAME_THICKNESS, text_font};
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

/// メニュー(項目から1つ選ぶ)。項目(`MenuItem`)だけを子に持つ Entity に付ける。選んでいる項目の位置(子の順。先頭から始まる)と、列の数を持つ。項目の数は、子の数。
/// 項目は、`columns` 列のグリッドに、子の順で左から右、上から下へ並ぶ(1列なら縦に並ぶ)。作るときは `(menu, menu.node())` と並べ、グリッドの `Node` を付ける。
/// どの項目で何をするかは、項目に付けた印の Component で決める(位置では決めない)。動かすのは `menu_input_system`、描くのは `menu_view_system`。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Menu {
    selected: usize,
    columns: usize,
}

impl Default for Menu {
    /// 1列のメニュー。
    fn default() -> Self {
        Self::new(1)
    }
}

impl Menu {
    /// `columns` 列のメニュー。`columns` が 0 だと、項目が並ばないので、パニックする。
    pub fn new(columns: usize) -> Self {
        assert!(columns > 0, "メニューの列は 1 以上にする");
        Self {
            selected: 0,
            columns,
        }
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    /// 項目を `columns` 列のグリッドに並べる `Node`。列は同じ幅で、項目の間は `GAP`。
    pub fn node(&self) -> Node {
        Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::flex(self.columns as u16, 1.0),
            row_gap: Val::Px(Self::GAP),
            column_gap: Val::Px(Self::GAP),
            ..default()
        }
    }

    /// 項目の間隔。
    pub const GAP: f32 = Screen::ROW_GAP;

    /// 選んでいる項目の位置(子の順)。
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// 選んでいる項目の Entity。`children` は、このメニューの子。
    pub fn chosen(&self, children: &Children) -> Option<Entity> {
        children.get(self.selected).copied()
    }

    /// 項目が `count` 個あるとき(`count` は 1 以上)、1行上の項目を選ぶ。先頭の行では、先頭の項目になる。
    pub fn up(self, count: usize) -> Self {
        self.at(self.selected.saturating_sub(self.columns).min(count - 1))
    }

    /// 項目が `count` 個あるとき、1行下の項目を選ぶ。1行下がなければ(最後の行の下、または最後の行の途中に何もないとき)、最後の項目になる。
    pub fn down(self, count: usize) -> Self {
        self.at((self.selected + self.columns).min(count - 1))
    }

    /// 項目が `count` 個あるとき、1つ前の項目を選ぶ。先頭の前は末尾。
    pub fn left(self, count: usize) -> Self {
        self.at((self.selected + count - 1) % count)
    }

    /// 項目が `count` 個あるとき、1つ後の項目を選ぶ。末尾の後は先頭。
    pub fn right(self, count: usize) -> Self {
        self.at((self.selected + 1) % count)
    }

    fn at(self, selected: usize) -> Self {
        Self { selected, ..self }
    }
}

/// メニューの項目(UI)の印。枠つきのボタン(`Node` の枠、`BorderColor`、`BackgroundColor`)を必須にする。`Menu` の子にする。
/// 中身(文字など)は、子として、項目を作る画面が持つ(文字の書き換えも、その画面が行う)。選んでいるかどうかの枠と地の色は、`menu_view_system` が決める。
/// 文字だけのボタンは、`MenuItem::label` で作る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(
    Node = MenuItem::node(),
    BorderColor = BorderColor::all(FRAME_COLOR),
    BackgroundColor = BackgroundColor(Color::NONE)
)]
pub struct MenuItem;

impl MenuItem {
    /// 項目の文字の大きさ。
    pub const FONT: f32 = 36.0;

    /// 枠つきで、中身を中央に置く `Node`。
    pub fn node() -> Node {
        Node {
            padding: UiRect::axes(Val::Px(48.0), Val::Px(14.0)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        }
    }

    /// 文字だけのボタン。
    pub fn label(text: impl Into<String>) -> impl Bundle {
        (Self, children![(Text::new(text), text_font(Self::FONT))])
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
