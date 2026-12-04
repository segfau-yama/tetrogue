use super::system::{player_spawn_system, run_end_system};
use super::view::{banner_setup_system, run_end_setup_system};
use crate::game::shared::schedule::{AppState, EnterSet};
use bevy::prelude::*;

/// ランの最初の戦闘(`OnEnter(Battle)` の `EnterSet::Run`)で、プレイヤーの Entity(`Player` と `Run`)を作る。
/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Spawn`)に上部の帯の Entity(`Banner`)を作り、ラン終了(`OnEnter(RunEnd)`)に結果の画面を作る。ラン終了画面では、決定キーでショップへ進む。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Battle),
            (
                player_spawn_system.in_set(EnterSet::Run),
                banner_setup_system.in_set(EnterSet::Spawn),
            ),
        )
        .add_systems(OnEnter(AppState::RunEnd), run_end_setup_system)
        .add_systems(Update, run_end_system.run_if(in_state(AppState::RunEnd)));
    }
}
