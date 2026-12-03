//! タイトル画面の描画(UI)。タイトルと、メニューの項目。選んでいる項目は、色と「>」で示す。
use crate::game::shared::layout::Fonts;
use crate::game::shared::schedule::AppState;
use crate::game::title::component::{Choice, Menu, MenuItem};
use bevy::prelude::*;

/// タイトルとメニューの文字の大きさ、行の間隔。
pub const TITLE_FONT: f32 = 120.0;
pub const ITEM_FONT: f32 = 48.0;
pub const ITEM_GAP: f32 = 20.0;
/// 選んでいる項目と、ほかの項目の色。
pub const SELECTED_COLOR: Color = Color::srgb(1.0, 0.9, 0.3);
pub const NORMAL_COLOR: Color = Color::srgb(0.6, 0.62, 0.7);

/// 項目の表示名。
pub fn label(choice: Choice) -> &'static str {
    match choice {
        Choice::Start => "ラン開始",
        Choice::Quit => "終了",
    }
}

/// タイトル画面(UI)。`OnEnter(Title)` で作り、タイトルを出るときに消える。選択の `Menu` は、ここで作る。
pub fn title_setup_system(mut commands: Commands, fonts: Res<Fonts>) {
    commands
        .spawn((
            Menu::default(),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(ITEM_GAP),
                ..default()
            },
            DespawnOnExit(AppState::Title),
        ))
        .with_children(|screen| {
            screen.spawn((
                Text::new("TETROGUE"),
                fonts.text(TITLE_FONT),
                TextShadow::default(),
            ));
            for choice in Choice::ALL {
                screen.spawn((
                    MenuItem(choice),
                    Text::new(label(choice)),
                    fonts.text(ITEM_FONT),
                    TextColor(NORMAL_COLOR),
                    TextShadow::default(),
                ));
            }
        });
}

/// 選択が変わったとき(作った直後を含む)、項目の色と「>」を更新する。
pub fn menu_view_system(
    menu: Single<&Menu, Changed<Menu>>,
    mut items: Query<(&MenuItem, &mut Text, &mut TextColor)>,
) {
    for (item, mut text, mut color) in &mut items {
        let selected = item.0 == menu.selected();
        let shown = if selected {
            format!("> {}", label(item.0))
        } else {
            label(item.0).to_string()
        };
        if text.0 != shown {
            text.0 = shown;
        }
        color.set_if_neq(TextColor(if selected {
            SELECTED_COLOR
        } else {
            NORMAL_COLOR
        }));
    }
}
