use super::config::{BoardConfig, ControlConfig, HandlingConfig};
use super::systems::{
    game_over_system, gravity_system, hard_drop_pressed, hard_drop_system, hold_not_pressed,
    hold_pressed, hold_system, output_system, quit_input_system, refill_system, rotate_system,
    setup_system, shift_system, soft_drop_system,
};
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use bevy::prelude::*;
use bevy::winit::{UpdateMode, WinitSettings};
use std::time::Duration;

pub struct CuiPlugin;

impl Plugin for CuiPlugin {
    fn build(&self, app: &mut App) {
        // 描画をしないと垂直同期の待ち時間がないので、更新を1秒に約60回に抑える。
        let frame = Duration::from_secs_f64(1.0 / 60.0);
        app.insert_resource(WinitSettings {
            focused_mode: UpdateMode::reactive(frame),
            unfocused_mode: UpdateMode::reactive_low_power(frame),
        })
        .insert_resource(BoardConfig::load())
        .insert_resource(ControlConfig::load())
        .insert_resource(HandlingConfig::load())
        .add_systems(Startup, setup_system)
        .configure_sets(
            Update,
            (
                CuiSet::SpawnCheck,
                CuiSet::Operate,
                CuiSet::OperateCheck,
                CuiSet::Fall,
                CuiSet::FallCheck,
                CuiSet::Refill,
                CuiSet::Output,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                quit_input_system,
                // ミノが出た直後に置けるかを確かめ、置けないミノを動かさないようにする。
                game_over_system.in_set(CuiSet::SpawnCheck),
                (
                    shift_system,
                    hold_system.run_if(hold_pressed),
                    // ホールドを押した更新では、ほかの操作をしない。
                    (
                        rotate_system::<BevyNormalRotationService>,
                        rotate_system::<BevySuperRotationService>,
                        hard_drop_system.run_if(hard_drop_pressed),
                    )
                        .chain()
                        .run_if(hold_not_pressed),
                )
                    .chain()
                    .in_set(CuiSet::Operate),
                game_over_system.in_set(CuiSet::OperateCheck),
                (soft_drop_system, gravity_system)
                    .chain()
                    .in_set(CuiSet::Fall),
                game_over_system.in_set(CuiSet::FallCheck),
                refill_system.in_set(CuiSet::Refill),
                output_system.in_set(CuiSet::Output),
            ),
        );
    }
}

/// Update の実行順。上から順に実行する。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum CuiSet {
    SpawnCheck,
    Operate,
    OperateCheck,
    Fall,
    FallCheck,
    Refill,
    Output,
}
