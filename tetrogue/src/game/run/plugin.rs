use super::system::{player_spawn_system, run_end_system};
use super::view::{
    banner_setup_system, life_view_system, reward_header_setup_system, run_end_setup_system,
};
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use crate::game::shared::ui::system::menu_input_system;
use bevy::prelude::*;

/// ランの最初の戦闘(`OnEnter(Battle)` の `EnterSet::Run`)で、プレイヤーの Entity(`Player`、`Run`、`Life`)を作る。
/// 戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Spawn`)に上部の帯の Entity(`Banner`)を作り、ラン終了(`OnEnter(RunEnd)`)に結果の画面を、獲得画面に入ったとき(`OnEnter(Reward)`)に見出しを作る。ラン終了画面では、「ショップへ」「タイトルへ」のメニューを決定して進む(`run_end_system`)。戦闘中は、ライフが変わると帯の LIFE の文字を書き換える(`Set::Render`)。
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
        .add_systems(OnEnter(AppState::Reward), reward_header_setup_system)
        .add_systems(OnEnter(AppState::RunEnd), run_end_setup_system)
        .add_systems(
            Update,
            run_end_system
                .after(menu_input_system)
                .run_if(in_state(AppState::RunEnd)),
        )
        .add_systems(Update, life_view_system.in_set(Set::Render));
    }
}
