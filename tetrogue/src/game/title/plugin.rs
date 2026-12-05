use super::system::{menu_system, quit_system};
use super::view::{title_relics_system, title_setup_system};
use crate::game::shared::schedule::AppState;
use crate::game::shared::ui::system::menu_input_system;
use bevy::prelude::*;

/// タイトル画面の作成(`OnEnter(Title)`)、左下の永続レリック行の反映(`title_relics_system`)、メニューの決定(タイトルの間だけ。選択と描画は `shared/ui`)、終了キー(どの State でも)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Title), title_setup_system)
            .add_systems(
                Update,
                (
                    quit_system,
                    title_relics_system.run_if(in_state(AppState::Title)),
                    menu_system
                        .run_if(in_state(AppState::Title))
                        .after(menu_input_system),
                ),
            );
    }
}
