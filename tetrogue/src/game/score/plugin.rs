use super::system::{
    b2b_bonus_system, card_define_system, clear_bonus_system, combo_bonus_system,
    perfect_clear_bonus_system, rule_setup_system, spin_bonus_system,
};
use super::view::{score_system, scorer_setup_system};
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// プレイヤーへの点数表の既定値の追加(`Player` の追加を見る)と、カードの定義(スピン強化(ミノの種類ごとに7枚)、REN 強化、B2B 強化、パーフェクトクリア強化。`Startup`)。
/// 戦闘の開始時(`OnEnter(Battle)`)は、`EnterSet::Build` で、持っているカードから点数表を既定値から作り直し、`EnterSet::Spawn` で、得点板の Entity(`Scorer`)を作る。
/// 得点板の変化の反映は `Set::Render`。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(Startup, card_define_system)
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    (
                        spin_bonus_system,
                        combo_bonus_system,
                        b2b_bonus_system,
                        perfect_clear_bonus_system,
                        clear_bonus_system,
                    )
                        .in_set(EnterSet::Build),
                    scorer_setup_system.in_set(EnterSet::Spawn),
                ),
            )
            .add_systems(Update, score_system.in_set(Set::Render));
    }
}
