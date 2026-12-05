use super::system::{
    controller_spawn_system, debuff_define_system, gravity_system, hard_drop_pressed,
    hard_drop_system, lock_down_system, lock_system, relic_define_system, rotate_system,
    rule_setup_system, shift_system, soft_drop_system,
};
use super::view::{ghost_setup_system, ghost_system, mino_spawn_system, mino_system};
use crate::game::core::services::rotation::normal::NormalRotation;
use crate::game::core::services::rotation::srs::SrsRotation;
use crate::game::mino::component::{Ghost, Srs};
use crate::game::shared::schedule::{AppState, EnterSet, Set};
use crate::game::shared::system::flag_system;
use bevy::prelude::*;

/// レリックの定義(SRS、ロックダウン、ゴースト。`Startup`)とデバフの定義(加速、回転制限。`Startup`)と、プレイヤーへのルールの値(`GravityInterval`、`LockDownRule`)の基準値の追加(`Player` の追加を見る)と、
/// 戦闘の開始時(`EnterSet::Build`)の、レリックからのルールの作り直し(`Srs`・`Ghost` の印の付け外し、`LockDownRule`)と、戦闘の開始時の操作の Entity(`Controller`。`Gravity`、`Shift`、`SoftDrop`)とゴーストの作成(`EnterSet::Spawn`)と、
/// ミノの操作(`Set::Operate`。回転は、`Srs` の有無で2つの登録のどちらかが動く)、重力(`Set::Fall`)、固定(`Set::Lock`)の system と、
/// 操作中のミノとゴーストの描画(毎フレーム `Set::Render` で反映する)を登録する。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_observer(rule_setup_system)
            .add_systems(Startup, (relic_define_system, debuff_define_system))
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    (flag_system::<Srs>, flag_system::<Ghost>, lock_down_system)
                        .in_set(EnterSet::Build),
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
