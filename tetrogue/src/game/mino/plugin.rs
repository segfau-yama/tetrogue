use super::system::{
    controller_spawn_system, gravity_system, hard_drop_pressed, hard_drop_system, lock_system,
    rotate_system, rule_setup_system, shift_system, soft_drop_system,
};
use super::view::{ghost_setup_system, ghost_system, mino_spawn_system, mino_system};
use crate::game::core::services::rotation::normal::NormalRotation;
use crate::game::core::services::rotation::srs::SrsRotation;
use crate::game::mino::component::Srs;
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use bevy::prelude::*;

/// プレイヤーへのルールの値(`GravityInterval`、`LockDownRule`)の追加(`Player` の追加を見る)と、戦闘の開始時の操作の Entity(`Controller`。`Gravity`、`Shift`、`SoftDrop`)とゴーストの作成(`EnterSet::Spawn`)と、
/// ミノの操作(`Set::Operate`。回転は、`Srs` の有無で2つの登録のどちらかが動く)、重力(`Set::Fall`)、固定(`Set::Lock`)の system と、
/// 操作中のミノとゴーストの描画(毎フレーム `Set::Render` で反映する)を登録する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    controller_spawn_system.in_set(EnterSet::Spawn),
                    ghost_setup_system.in_set(EnterSet::Spawn),
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        shift_system,
                        rotate_system::<SrsRotation, With<Srs>>,
                        rotate_system::<NormalRotation, Without<Srs>>,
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
