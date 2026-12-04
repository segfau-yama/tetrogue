use super::system::{card_system, offer_system};
use super::view::card_setup_system;
use crate::game::shared::schedule::RewardStep;
use crate::game::shared::ui::system::menu_input_system;
use bevy::prelude::*;

/// 獲得画面のカードの段。入ったとき(`OnEnter(RewardStep::Card)`)に、提示を選んでから(`offer_system`)、画面を作る(`card_setup_system`)。
/// カードの段の間は、決定(`card_system`)が動く(選択と項目の描画は `shared/ui`)。
/// カードの効果と定義は、効果のフォルダが持つ。ここは、定義を探して持たせるだけ(効果の型を知らない)。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RewardStep::Card),
            (offer_system, card_setup_system).chain(),
        )
        .add_systems(
            Update,
            card_system
                .after(menu_input_system)
                .run_if(in_state(RewardStep::Card)),
        );
    }
}
