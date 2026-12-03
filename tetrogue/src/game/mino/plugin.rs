use super::system::{
    gravity_system, hard_drop_pressed, hard_drop_system, lock_system, reset_system, rotate_system,
    rule_setup_system, shift_system, soft_drop_system,
};
use super::view::{ghost_setup_system, ghost_system, mino_spawn_system, mino_system};
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// プレイヤーへのルールの値(`GravityInterval`、`LockDown`)の追加(`Player` の追加を見る)と、戦闘の開始時の操作の状態(`Gravity`、`Shift`、`SoftDrop`)の作り直し(`EnterSet::Rule`)と、
/// ミノの操作(`Set::Operate`)、重力(`Set::Fall`)、固定(`Set::Lock`)の system と、
/// 操作中のミノとゴーストの描画(戦闘の開始時にゴーストを作り、毎フレーム `Set::Render` で反映する)を登録する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    reset_system.in_set(EnterSet::Rule),
                    ghost_setup_system.in_set(EnterSet::View),
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        shift_system,
                        rotate_system,
                        hard_drop_system.run_if(hard_drop_pressed),
                    )
                        .chain()
                        .in_set(Set::Operate),
                    (soft_drop_system, gravity_system).chain().in_set(Set::Fall),
                    lock_system.in_set(Set::Lock),
                    (mino_spawn_system, mino_system, ghost_system)
                        .chain()
                        .in_set(Set::Render),
                ),
            );
    }
}
