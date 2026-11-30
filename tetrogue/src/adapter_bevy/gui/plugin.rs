use super::config::{BoardConfig, ControlConfig, HandlingConfig};
use super::models::GuiLocked;
use super::systems::{
    game_over_system, gravity_system, hard_drop_pressed, hard_drop_system, hold_not_pressed,
    hold_pressed, hold_system, quit_input_system, refill_system, rotate_system, setup_system,
    shift_system, soft_drop_system, stats_time_system,
};
use crate::adapter_bevy::core::services::{BevyNormalRotationService, BevySuperRotationService};
use bevy::prelude::*;

/// ゲームの進行と入力。ウィンドウや GPU がなくても動く。描画は `GuiViewPlugin` が行う。
pub struct GuiPlugin;

impl Plugin for GuiPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<GuiLocked>()
            .insert_resource(BoardConfig::load())
            .insert_resource(ControlConfig::load())
            .insert_resource(HandlingConfig::load())
            .add_systems(Startup, setup_system)
            .configure_sets(
                Update,
                (
                    GuiSet::SpawnCheck,
                    GuiSet::Operate,
                    GuiSet::OperateCheck,
                    GuiSet::Fall,
                    GuiSet::FallCheck,
                    GuiSet::Refill,
                    GuiSet::Output,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    quit_input_system,
                    // ミノが出た直後に置けるかを確かめ、置けないミノを動かさないようにする。
                    game_over_system.in_set(GuiSet::SpawnCheck),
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
                        .in_set(GuiSet::Operate),
                    game_over_system.in_set(GuiSet::OperateCheck),
                    (soft_drop_system, gravity_system)
                        .chain()
                        .in_set(GuiSet::Fall),
                    game_over_system.in_set(GuiSet::FallCheck),
                    // ゲームオーバーの判定のあとに時間を進めるので、終わった更新からは進まない。
                    (refill_system, stats_time_system).in_set(GuiSet::Refill),
                ),
            );
    }
}

/// Update の実行順。上から順に実行する。`Output` は描画の system を置く位置。
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum GuiSet {
    SpawnCheck,
    Operate,
    OperateCheck,
    Fall,
    FallCheck,
    Refill,
    Output,
}
