use super::system::{gain_system, restore_relics_system};
use super::view::{gain_view_system, relic_bar_setup_system};
use crate::game::shared::schedule::{AppState, EnterSet};
use bevy::prelude::*;

/// `Player` ができたとき、永続のレリックを戻す(`restore_relics_system`。observer)。戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Spawn`)に、持っているレリックの行(`RelicBar`)を作る。
/// 獲得画面に入ったとき(`OnEnter(Reward)`)に、取れるレリックを1つ選んで自動で持たせてから(`gain_system`)、取った行を作る(`gain_view_system`)。
/// レリックの効果と定義は、効果のフォルダが持つ。ここは、定義を探して持たせるだけ(効果の型を知らない)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(restore_relics_system)
            .add_systems(
                OnEnter(AppState::Battle),
                relic_bar_setup_system.in_set(EnterSet::Spawn),
            )
            .add_systems(
                OnEnter(AppState::Reward),
                (gain_system, gain_view_system).chain(),
            );
    }
}
