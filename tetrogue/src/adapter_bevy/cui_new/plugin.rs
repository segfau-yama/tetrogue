use super::systems::{display_system, output_system};
use crate::adapter_bevy::core;
use bevy::prelude::*;
use bevy::winit::{UpdateMode, WinitSettings};
use std::time::Duration;

/// `core::Plugin` に、ターミナルへの出力(`Display` を付ける system と `output_system`)と、更新間隔を加える。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        // 描画をしないと垂直同期の待ち時間がないので、更新を1秒に約60回に抑える。
        let frame = Duration::from_secs_f64(1.0 / 60.0);
        app.add_plugins(core::Plugin)
            .insert_resource(WinitSettings {
                focused_mode: UpdateMode::reactive(frame),
                unfocused_mode: UpdateMode::reactive_low_power(frame),
            })
            .add_systems(
                Update,
                (display_system, output_system)
                    .chain()
                    .after(core::Set::Refill),
            );
    }
}
