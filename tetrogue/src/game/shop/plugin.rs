use super::system::shop_system;
use super::view::shop_setup_system;
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::system::menu_input_system;
use bevy::prelude::*;

/// ショップ画面の作成(`OnEnter(Shop)`)と、メニューの決定(ショップの間だけ。選択と描画は `shared/ui`)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Shop), shop_setup_system)
            .add_systems(
                Update,
                shop_system
                    .after(menu_input_system)
                    .run_if(in_state(AppState::Shop)),
            );
    }
}
