use super::component::{Relics, Run};
use super::system::{relics_setup_system, run_end_system};
use super::view::{banner_setup_system, run_end_setup_system};
use crate::game::shared::schedule::{AppState, EnterSet};
use bevy::prelude::*;

/// `Run` の登録(タイトルから始めるときに、新しい値に置き換わる)と、`Relics`(ラン中のレリックの持ち物)の登録。
/// `Relics` は、ランの最初の戦闘(`EnterSet::Run`)で、永続のレリックから作り直す。
/// 戦闘の開始時(`OnEnter(Battle)`)に上部の帯を作り、ラン終了(`OnEnter(RunEnd)`)に結果の画面を作る。ラン終了画面では、決定キーでタイトルへ戻る。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Run>()
            .init_resource::<Relics>()
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    relics_setup_system.in_set(EnterSet::Run),
                    banner_setup_system.in_set(EnterSet::View),
                ),
            )
            .add_systems(OnEnter(AppState::RunEnd), run_end_setup_system)
            .add_systems(Update, run_end_system.run_if(in_state(AppState::RunEnd)));
    }
}
