use super::system::{offer_system, restore_relics_system, reward_system};
use super::view::{relic_bar_setup_system, reward_setup_system};
use crate::game::shared::schedule::{AppState, EnterSet};
use crate::game::shared::ui::view::menu_view_system;
use bevy::prelude::*;

/// `Player` ができたとき、永続のレリックを戻す(`restore_relics_system`。observer)。戦闘の開始時(`OnEnter(Battle)` の `EnterSet::Spawn`)に、持っているレリックの行(`RelicBar`)を作る。
/// 獲得画面(`OnEnter(Reward)`)では、提示を選んでから(`offer_system`)、画面を作る(`reward_setup_system`)。
/// 獲得画面の間は、選択と決定(`reward_system`)が動く(項目の描画は `shared/ui` の `menu_view_system`)。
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
