use super::style::BACKGROUND;
use super::systems::{
    board_system, game_over_system, mino_system, score_system, setup_system, smooth_system,
    spawn_system, ui_scale_system,
};
use crate::adapter_bevy::core;
use bevy::prelude::*;

/// `core::Plugin` に、起動時の作成(カメラ、盤面、HUD)と、状態を画面に反映する system と、動きの system を加える。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(core::Plugin)
            .insert_resource(ClearColor(BACKGROUND))
            .init_resource::<UiScale>()
            .add_systems(Startup, setup_system)
            .configure_sets(
                Update,
                (Set::Sync, Set::Animate).chain().after(core::Set::Refill),
            )
            .add_systems(
                Update,
                (
                    ui_scale_system,
                    board_system,
                    (spawn_system, mino_system).chain(),
                    score_system,
                    game_over_system,
                )
                    .in_set(Set::Sync),
            )
            .add_systems(Update, smooth_system.in_set(Set::Animate));
    }
}

/// GUI の Update の実行順。`core::Set::Refill` のあとに、上から順に実行する。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Set {
    /// 状態(`Board`・`Mino`・`ScoreBoard`・`GameOver`)を、画面の Entity に反映する。
    Sync,
    /// 目標に向かって動かす。
    Animate,
}
