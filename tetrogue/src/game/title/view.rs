//! タイトル画面の描画(UI)。タイトルと、メニューの項目。メニューの描画は `shared/ui`(`menu_view_system`)。
use crate::game::save::component::Profile;
use crate::game::shared::layout::text_font;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::Screen;
use crate::game::shared::ui::component::{Menu, MenuItem};
use crate::game::title::component::{Quit, Shop, Start};
use bevy::prelude::*;

/// タイトルの文字の大きさ。
const TITLE_FONT: f32 = 120.0;

/// 四隅の表示の文字の大きさと、画面の端からの余白。
const CORNER_FONT: f32 = 36.0;
const CORNER_MARGIN: f32 = 40.0;

/// ゴールドの累計の表示。
fn gold_text(profile: &Profile) -> String {
    format!("GOLD {}", profile.gold())
}

/// 最高到達階の表示。
fn best_floor_text(profile: &Profile) -> String {
    format!("最高到達 FLOOR {}", profile.best_floor())
}

/// 右上(`top`)か右下の位置。
fn corner(top: bool) -> Node {
    Node {
        position_type: PositionType::Absolute,
        right: Val::Px(CORNER_MARGIN),
        top: if top {
            Val::Px(CORNER_MARGIN)
        } else {
            Val::Auto
        },
        bottom: if top {
            Val::Auto
        } else {
            Val::Px(CORNER_MARGIN)
        },
        ..default()
    }
}

/// タイトル画面(UI)。`OnEnter(Title)` で作り、タイトルを出るときに消える。メニュー(`Menu`)は、ここで作る。
pub fn title_setup_system(mut commands: Commands, profile: Res<Profile>) {
    commands
        .spawn((Screen, DespawnOnExit(AppState::Title)))
        .with_children(|screen| {
            screen.spawn((Text::new("TETROGUE"), text_font(TITLE_FONT)));
            let menu = Menu::default();
            screen.spawn((
                menu,
                menu.node(),
                children![
                    (MenuItem::label("ラン開始"), Start),
                    (MenuItem::label("ショップ"), Shop),
                    (MenuItem::label("終了"), Quit)
                ],
            ));
            // 右上にゴールド、右下に最高到達階。
            screen.spawn((
                Text::new(gold_text(&profile)),
                text_font(CORNER_FONT),
                corner(true),
            ));
            screen.spawn((
                Text::new(best_floor_text(&profile)),
                text_font(CORNER_FONT),
                corner(false),
            ));
        });
}
