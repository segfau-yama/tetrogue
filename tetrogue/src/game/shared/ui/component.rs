use crate::game::shared::layout::{
    FRAME_COLOR, FRAME_THICKNESS, NORMAL_COLOR, PANEL_COLOR, SELECTED_COLOR, text_font, ui_node,
};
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

/// UI 版の枠つきの箱の印。縦並びの `Node`、枠の色(`FRAME_COLOR`)、地の色(`PANEL_COLOR`)を必須にする。
/// 戦闘画面用のスプライトの枠(`Frame`)とは別。横並びにするなら `(Panel, Panel::row())`、絶対位置の横並びなら `(Panel, Panel::row_at(center, size))` を使う。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(
    Node = Panel::node(),
    BorderColor = BorderColor::all(FRAME_COLOR),
    BackgroundColor = BackgroundColor(PANEL_COLOR)
)]
pub struct Panel;

impl Panel {
    /// 内側の余白。
    pub const PADDING: f32 = 24.0;
    /// 子の間隔。
    pub const GAP: f32 = 16.0;

    /// 枠つきで、子を縦に並べる `Node`。
    pub fn node() -> Node {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(Self::GAP),
            padding: UiRect::all(Val::Px(Self::PADDING)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            ..default()
        }
    }

    /// 枠つきで、子を横に並べて縦中央にそろえる `Node`。
    pub fn row() -> Node {
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(Self::GAP),
            padding: UiRect::all(Val::Px(Self::PADDING)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            ..default()
        }
    }

    /// `ui_node(center, size)` の位置と大きさに、`Panel::row` の並び・余白・枠を合わせた `Node`。
    pub fn row_at(center: Vec2, size: Vec2) -> Node {
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(Self::GAP),
            padding: UiRect::all(Val::Px(Self::PADDING)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            ..ui_node(center, size)
        }
    }
}

/// 画面上部の枠つきの横長バーの印。幅いっぱい・左右寄せの `Node` と枠の色(`FRAME_COLOR`)を必須にする。
/// 絶対位置に置くなら `(HeaderBar, HeaderBar::at(center, size))` を使う。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(Node = HeaderBar::node(), BorderColor = BorderColor::all(FRAME_COLOR))]
pub struct HeaderBar;

impl HeaderBar {
    /// 左右の内側の余白。
    pub const PADDING_X: f32 = 24.0;
    /// 上下の内側の余白。
    pub const PADDING_Y: f32 = 12.0;

    /// 幅いっぱいで、子を左右の端へ離して縦中央にそろえる `Node`。
    pub fn node() -> Node {
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(Self::PADDING_X), Val::Px(Self::PADDING_Y)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            ..default()
        }
    }

    /// `ui_node(center, size)` の位置と大きさに、`HeaderBar::node` の並び・余白・枠を合わせた `Node`。
    pub fn at(center: Vec2, size: Vec2) -> Node {
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(Self::PADDING_X), Val::Px(Self::PADDING_Y)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            ..ui_node(center, size)
        }
    }
}

/// 略号アイコンの枠の印。最小幅と高さが `SIZE` の枠つき `Node` と枠の色(`NORMAL_COLOR`)を必須にする。
/// 短い略号は正方形に収まり、長めの略号(`NEXT×6` など)でも幅が広がってはみ出さない。略号の文字だけを入れるなら `IconBox::label` を使う。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(Node = IconBox::node(), BorderColor = BorderColor::all(NORMAL_COLOR))]
pub struct IconBox;

impl IconBox {
    /// 枠の最小幅と高さ。
    pub const SIZE: f32 = 68.0;
    /// 中の文字の大きさ。
    pub const FONT: f32 = 20.0;
    /// 左右の内側の余白。
    pub const PADDING_X: f32 = 8.0;

    /// 最小幅・高さが `SIZE` で、中身を中央に置く `Node`。
    pub fn node() -> Node {
        Node {
            min_width: Val::Px(Self::SIZE),
            height: Val::Px(Self::SIZE),
            padding: UiRect::horizontal(Val::Px(Self::PADDING_X)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        }
    }

    /// 略号の文字を入れたアイコン枠。
    pub fn label(text: impl Into<String>) -> impl Bundle {
        (Self, children![(Text::new(text), text_font(Self::FONT))])
    }
}

/// 見出しの文字の印。`HeadingText::new` で、見出しの大きさ(`FONT`)と色(`COLOR`)を付けた `Text` の組を作る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeadingText;

impl HeadingText {
    /// 見出しの文字の大きさ。
    pub const FONT: f32 = 30.0;
    /// 見出しの文字の色。
    pub const COLOR: Color = SELECTED_COLOR;

    /// 見出しの文字(`HeadingText`・`Text`・`TextFont`・`TextColor`)。
    #[allow(clippy::new_ret_no_self)]
    pub fn new(text: impl Into<String>) -> impl Bundle {
        (
            Self,
            Text::new(text),
            text_font(Self::FONT),
            TextColor(Self::COLOR),
        )
    }
}

/// 本文の文字の印。`BodyText::new` で、本文の大きさ(`FONT`)と色(`COLOR`)を付けた `Text` の組を作る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BodyText;

impl BodyText {
    /// 本文の文字の大きさ。
    pub const FONT: f32 = 24.0;
    /// 本文の文字の色。
    pub const COLOR: Color = Color::WHITE;

    /// 本文の文字(`BodyText`・`Text`・`TextFont`・`TextColor`)。
    #[allow(clippy::new_ret_no_self)]
    pub fn new(text: impl Into<String>) -> impl Bundle {
        (
            Self,
            Text::new(text),
            text_font(Self::FONT),
            TextColor(Self::COLOR),
        )
    }
}

/// 補足・説明の文字の印。`NoteText::new` で、補足の大きさ(`FONT`)と色(`COLOR`)を付けた `Text` の組を作る。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoteText;

impl NoteText {
    /// 補足の文字の大きさ。
    pub const FONT: f32 = 20.0;
    /// 補足の文字の色。
    pub const COLOR: Color = NORMAL_COLOR;

    /// 補足の文字(`NoteText`・`Text`・`TextFont`・`TextColor`)。
    #[allow(clippy::new_ret_no_self)]
    pub fn new(text: impl Into<String>) -> impl Bundle {
        (
            Self,
            Text::new(text),
            text_font(Self::FONT),
            TextColor(Self::COLOR),
        )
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

    /// カード型の選択ボタンの `Node`。中身を縦に積み、幅いっぱいに広げる。
    pub fn card_node() -> Node {
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            justify_content: JustifyContent::FlexStart,
            row_gap: Val::Px(14.0),
            padding: UiRect::all(Val::Px(24.0)),
            border: UiRect::all(Val::Px(FRAME_THICKNESS)),
            ..default()
        }
    }

    /// 複数列の `Menu` で、`columns` 列ぶんの幅を占めるボタンの `Node`(最下行の「スキップ」「もどる」用)。
    pub fn span_node(columns: u16) -> Node {
        Node {
            grid_column: GridPlacement::span(columns),
            ..Self::node()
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
