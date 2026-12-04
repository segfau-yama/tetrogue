use super::system::{
    damage_system, judge_system, messages_clear_system, miss_system, queue_system, record_system,
    rise_system, rule_setup_system,
};
use super::view::{bout_setup_system, incoming_view_system};
use crate::game::enemy::system::attack_system;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// プレイヤーへの `OffsetRate` の追加(`Player` の追加を見る)と、戦闘の開始時(`OnEnter(Battle)`)の、前の戦闘の Message の掃除と、戦闘の Entity(`Bout`。記録、キュー、ゲージ)の作成(`EnterSet::Spawn`)。
/// 戦闘中は、`Set::Battle` で、キュー、ダメージと相殺、せり上がりの順に動く(敵の攻撃バーの進行 `attack_system` のあと)。
/// 戦闘の記録(経過時間と最大の REN。`record_system`)も `Set::Battle` で進める。そのあと `Set::Judge` で、ミスの流れ(`miss_system`。ライフを減らし、止まる時間のあと盤面を作り直す)と、勝敗(`judge_system`)を決め、`Set::Render` でゲージを更新する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    messages_clear_system.in_set(EnterSet::Spawn),
                    bout_setup_system.in_set(EnterSet::Spawn),
                ),
            )
            .add_systems(
                Update,
                (
                    (queue_system, damage_system, rise_system)
                        .chain()
                        .after(attack_system)
                        .in_set(Set::Battle),
                    record_system.in_set(Set::Battle),
                    miss_system.before(judge_system).in_set(Set::Judge),
                    judge_system.in_set(Set::Judge),
                    incoming_view_system.in_set(Set::Render),
                ),
            );
    }
}
