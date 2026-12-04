use super::system::{offer_system, relic_apply_system, reward_system};
use super::view::{reward_setup_system, reward_view_system};
use crate::game::shared::schedule::{AppState, EnterSet};
use bevy::prelude::*;

/// 戦闘の開始時(`OnEnter(Battle)`)に、持っているレリックからルールの値を作り直す(`EnterSet::Build`)。
/// 獲得画面(`OnEnter(RelicReward)`)では、提示を選んでから(`offer_system`)、画面を作る(`reward_setup_system`)。
/// 獲得画面の間は、選択と決定(`reward_system`)、項目の描画(`reward_view_system`)が動く。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Battle),
            relic_apply_system.in_set(EnterSet::Build),
        )
        .add_systems(
            OnEnter(AppState::RelicReward),
            (offer_system, reward_setup_system).chain(),
        )
        .add_systems(
            Update,
            (reward_system, reward_view_system)
                .chain()
                .run_if(in_state(AppState::RelicReward)),
        );
    }
}
