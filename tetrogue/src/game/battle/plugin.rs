use super::system::{
    damage_system, judge_system, queue_system, reset_system, rise_system, rule_setup_system,
};
use super::view::{gauge_setup_system, gauge_system};
use crate::game::enemy::system::attack_system;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// プレイヤーへの `OffsetRate` の追加(`Player` の追加を見る)と、戦闘の開始時(`OnEnter(Battle)`)のキューの入れ直しと郵便受けの掃除(`EnterSet::Player`)、ゲージの作成(`EnterSet::View`)。
/// 戦闘中は、`Set::Battle` で、キュー、ダメージと相殺、せり上がりの順に動く(敵の攻撃バーの進行 `attack_system` のあと)。
/// そのあと `Set::Judge` で勝敗を決め、`Set::Render` でゲージを更新する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    reset_system.in_set(EnterSet::Player),
                    gauge_setup_system.in_set(EnterSet::View),
                ),
            )
            .add_systems(
                Update,
                (
                    (queue_system, damage_system, rise_system)
                        .chain()
                        .after(attack_system)
                        .in_set(Set::Battle),
                    judge_system.in_set(Set::Judge),
                    gauge_system.in_set(Set::Render),
                ),
            );
    }
}
