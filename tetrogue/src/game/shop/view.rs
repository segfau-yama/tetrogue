//! ショップ画面の描画(UI)。メニューの描画は `shared/ui`(`menu_view_system`)。
use crate::game::shared::layout::text_font;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{Menu, MenuItem, Screen};
use crate::game::shop::component::Leave;
use bevy::prelude::*;

/// 見出しの文字の大きさ。
const TITLE_FONT: f32 = 72.0;

/// ショップ画面(UI)。`OnEnter(Shop)` で作り、ショップを出るときに消える。
pub fn shop_setup_system(mut commands: Commands) {
    commands
        .spawn((Screen, DespawnOnExit(AppState::Shop)))
        .with_children(|screen| {
            screen.spawn((Text::new("ショップ"), text_font(TITLE_FONT)));
            screen.spawn((Menu::default(), children![(MenuItem::new("もどる"), Leave)]));
        });
}
