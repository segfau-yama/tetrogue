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
