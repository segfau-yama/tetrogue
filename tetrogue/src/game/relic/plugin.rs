use super::system::{offer_system, relic_apply_system, reward_system};
use super::view::reward_setup_system;
use crate::game::shared::schedule::{AppState, EnterSet};
use crate::game::shared::ui::view::menu_view_system;
use bevy::prelude::*;

/// 戦闘の開始時(`OnEnter(Battle)`)に、持っているレリックからルールの値を作り直す(`EnterSet::Build`)。
/// 獲得画面(`OnEnter(Reward)`)では、提示を選んでから(`offer_system`)、画面を作る(`reward_setup_system`)。
/// 獲得画面の間は、選択と決定(`reward_system`)が動く(項目の描画は `shared/ui` の `menu_view_system`)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Battle),
            relic_apply_system.in_set(EnterSet::Build),
        )
        .add_systems(
            OnEnter(AppState::Reward),
            (offer_system, reward_setup_system).chain(),
        )
        .add_systems(
            Update,
            reward_system
                .before(menu_view_system)
                .run_if(in_state(AppState::Reward)),
        );
    }
}
