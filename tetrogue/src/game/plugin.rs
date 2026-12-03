use super::shared::config::{BoardConfig, ControlConfig, HandlingConfig};
use super::shared::layout::{camera_setup_system, ui_scale_system};
use super::shared::message::Locked;
use super::shared::schedule::{Set, StartupSet};
use super::{board, mino, next, score};
use bevy::prelude::*;

/// ゲーム全体。設定の読み込み、`Locked` の登録、system の実行順(`Set`)の設定を行い、関心事ごとの Plugin を束ねる。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Locked>()
            .init_resource::<UiScale>()
            .insert_resource(ClearColor(Color::BLACK))
            .add_systems(Startup, camera_setup_system.in_set(StartupSet::View))
            .add_systems(Update, ui_scale_system.in_set(Set::Render))
            .insert_resource(BoardConfig::load())
            .insert_resource(ControlConfig::load())
            .insert_resource(HandlingConfig::load())
            .configure_sets(
                Startup,
                (StartupSet::Player, StartupSet::Assets, StartupSet::View).chain(),
            )
            .configure_sets(
                Update,
                (
                    Set::SpawnCheck,
                    Set::Operate,
                    Set::OperateCheck,
                    Set::Fall,
                    Set::Lock,
                    Set::Next,
                    Set::FallCheck,
                    Set::Render,
                )
                    .chain(),
            )
            .add_plugins((board::Plugin, mino::Plugin, next::Plugin, score::Plugin));
    }
}
