use super::component::Relics;
use super::system::{player_spawn_system, relics_setup_system, run_end_system};
use super::view::{banner_setup_system, run_end_setup_system};
use crate::game::shared::schedule::{AppState, EnterSet};
use bevy::prelude::*;

/// ランの最初の戦闘(`OnEnter(Battle)` の `EnterSet::Run`)で、プレイヤーの Entity(`Player` と `Run`)を作る。`Relics`(ラン中のレリックの持ち物)も登録する。
/// `Relics` は、ランの最初の戦闘(`EnterSet::Run`)で、永続のレリックから作り直す。
/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Spawn`)に上部の帯の Entity(`Banner`)を作り、ラン終了(`OnEnter(RunEnd)`)に結果の画面を作る。ラン終了画面では、決定キーでタイトルへ戻る。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Relics>()
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    (player_spawn_system, relics_setup_system).in_set(EnterSet::Run),
                    banner_setup_system.in_set(EnterSet::Spawn),
                ),
            )
            .add_systems(OnEnter(AppState::RunEnd), run_end_setup_system)
            .add_systems(Update, run_end_system.run_if(in_state(AppState::RunEnd)));
    }
}
