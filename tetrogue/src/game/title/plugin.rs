use super::system::{menu_system, quit_system};
use super::view::{menu_view_system, title_setup_system};
use crate::game::shared::schedule::AppState;
use bevy::prelude::*;

/// タイトル画面の作成(`OnEnter(Title)`)、メニューの操作と描画(タイトルの間だけ)、終了キー(どの State でも)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Title), title_setup_system)
            .add_systems(
                Update,
                (
                    quit_system,
                    (menu_system, menu_view_system)
                        .chain()
                        .run_if(in_state(AppState::Title)),
                ),
            );
    }
}
