use super::systems::{camera_system, display_system, output_system};
use crate::adapter_bevy::core;
use bevy::prelude::*;

/// `core::Plugin` に、カメラと、描画(`Display` を付ける system と `output_system`)を加える。
pub struct Plugin;

impl bevy::prelude::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(core::Plugin)
            .insert_resource(ClearColor(Color::BLACK))
            .add_systems(Startup, camera_system)
            .add_systems(
                Update,
                (display_system, output_system)
                    .chain()
                    .after(core::Set::Refill),
            );
    }
}
