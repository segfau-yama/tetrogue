use super::system::settings_system;
use super::view::settings_setup_system;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::system::menu_input_system;
use bevy::prelude::*;

/// 設定画面の作成(`OnEnter(Settings)`)と、設定画面の間の決定処理。メニューの選択と描画は `shared/ui`。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Settings), settings_setup_system)
            .add_systems(
                Update,
                settings_system
                    .after(menu_input_system)
                    .run_if(in_state(AppState::Settings)),
            );
    }
}
