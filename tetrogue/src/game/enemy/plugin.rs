use super::component::EnemyStats;
use super::system::{attack_system, enemy_spawn_system};
use super::view::{attack_bar_system, health_system, panel_setup_system};
use crate::game::shared::config::EnemyConfig;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// 戦闘の開始時(`OnEnter(Battle)`)の敵の Entity の作成(`EnterSet::Player`)と、領域の描画の Entity の作成(`EnterSet::View`)。
/// 戦闘中は、攻撃バーの進行(`Set::Battle`。`battle/` の system より先)と、バーと文字の描画(`Set::Render`)を行う。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        // `game::Plugin` が、`add_plugins` より前に `EnemyConfig` を入れている前提。
        EnemyStats::check(app.world().resource::<EnemyConfig>());
        app.add_systems(
            OnEnter(AppState::Battle),
            (
                enemy_spawn_system.in_set(EnterSet::Player),
                panel_setup_system.in_set(EnterSet::View),
            ),
        )
        .add_systems(
            Update,
            (
                attack_system.in_set(Set::Battle),
                (attack_bar_system, health_system).in_set(Set::Render),
            ),
        );
    }
}
