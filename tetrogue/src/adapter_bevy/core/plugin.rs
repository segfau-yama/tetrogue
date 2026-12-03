use super::config::{BoardConfig, ControlConfig, HandlingConfig};
use super::events::{HardDropped, Locked};
use super::systems::{
    game_over_system, gravity_system, hard_drop_pressed, hard_drop_system, hold_not_pressed,
    hold_pressed, hold_system, lock_system, quit_input_system, refill_system, rotate_system,
    setup_system, shift_system, soft_drop_system,
};
use bevy::prelude::*;

/// ゲームの進行と入力。設定の読み込み、初期化、`Set` による system の実行順、`Locked`・`HardDropped` の登録を行う。
/// ウィンドウや描画はなくても動く。見た目は、各フロントエンドが `Mino` の追加に応じて付け、
/// 描画の system は `Set::Refill` のあとに置く。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Locked>()
            .add_message::<HardDropped>()
            .insert_resource(BoardConfig::load())
            .insert_resource(ControlConfig::load())
            .insert_resource(HandlingConfig::load())
            .add_systems(Startup, setup_system)
            .configure_sets(
                Update,
                (
                    Set::SpawnCheck,
                    Set::Operate,
                    Set::OperateCheck,
                    Set::Fall,
                    Set::Lock,
                    Set::FallCheck,
                    Set::Refill,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    quit_input_system,
                    // ミノが出た直後に置けるかを確かめ、置けないミノを動かさないようにする。
                    game_over_system.in_set(Set::SpawnCheck),
                    (
                        shift_system,
                        hold_system.run_if(hold_pressed),
                        // ホールドを押した更新では、ほかの操作をしない。
                        (rotate_system, hard_drop_system.run_if(hard_drop_pressed))
                            .chain()
                            .run_if(hold_not_pressed),
                    )
                        .chain()
                        .in_set(Set::Operate),
                    game_over_system.in_set(Set::OperateCheck),
                    (soft_drop_system, gravity_system).chain().in_set(Set::Fall),
                    lock_system.in_set(Set::Lock),
                    game_over_system.in_set(Set::FallCheck),
                    refill_system.in_set(Set::Refill),
                ),
            );
    }
}

/// Update の実行順。上から順に実行する。フロントエンドは、描画の system を `Set::Refill` のあとに置く。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Set {
    SpawnCheck,
    Operate,
    OperateCheck,
    Fall,
    Lock,
    FallCheck,
    Refill,
}
