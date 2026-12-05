//! 設定画面の描画(UI)。見出しと「もどる」のメニュー。メニューの描画は `shared/ui`(`menu_view_system`)。
use crate::game::settings::component::Leave;
use crate::game::shared::layout::text_font;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::component::{Menu, MenuItem, Screen};
use bevy::prelude::*;

/// 見出しの文字の大きさ。
const TITLE_FONT: f32 = 72.0;

/// 設定画面(UI)。`OnEnter(Settings)` で作り、設定画面を出るときに消える。
pub fn settings_setup_system(mut commands: Commands) {
    commands
        .spawn((Screen, DespawnOnExit(AppState::Settings)))
        .with_children(|screen| {
            screen.spawn((Text::new("設定"), text_font(TITLE_FONT)));
            let menu = Menu::default();
            screen.spawn((
                menu,
                menu.node(),
                children![(MenuItem::label("もどる"), Leave)],
            ));
        });
}
