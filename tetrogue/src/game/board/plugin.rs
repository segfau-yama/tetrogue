use super::system::{defeat_system, setup_system};
use super::view::{
    board_setup_system, board_system, defeated_setup_system, defeated_system, enemy_setup_system,
    textures_setup_system,
};
use crate::game::shared::schedule::{Set, StartupSet};
use bevy::prelude::*;

/// 起動時のプレイヤーの Entity の作成(`StartupSet::Player`)と、盤面の描画の Entity の作成(画像は `StartupSet::Assets`、そのほかは `StartupSet::View`)。
/// 出たミノが置けるかの確認は、ミノが出た直後(`Set::SpawnCheck`)、操作のあと(`Set::OperateCheck`)、固定と出現のあと(`Set::FallCheck`)に行う。
/// 盤面と敗北の描画は `Set::Render`。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_system.in_set(StartupSet::Player))
            .add_systems(
                Startup,
                (
                    board_setup_system,
                    enemy_setup_system,
                    defeated_setup_system,
                )
                    .in_set(StartupSet::View),
            )
            .add_systems(Startup, textures_setup_system.in_set(StartupSet::Assets))
            .add_systems(
                Update,
                (
                    defeat_system.in_set(Set::SpawnCheck),
                    defeat_system.in_set(Set::OperateCheck),
                    defeat_system.in_set(Set::FallCheck),
                    (board_system, defeated_system).in_set(Set::Render),
                ),
            );
    }
}
