use super::config::{BoardConfig, ControlConfig};
use super::systems::{
    game_input_system, game_over_system, gravity_system, output_system, quit_input_system,
    refill_system, setup_system,
};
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
        .add_systems(Startup, setup_system)
        .add_systems(
            Update,
            (
                quit_input_system,
                // ミノが出た直後に置けるかを確かめ、置けないミノを動かさないようにする。
                (
                    game_over_system,
                    game_input_system,
                    game_over_system,
                    gravity_system,
                    game_over_system,
                    refill_system,
                    output_system,
                )
                    .chain(),
            ),
        );
    }
}
