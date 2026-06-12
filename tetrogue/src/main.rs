mod config;
mod game;
mod render;

use bevy::prelude::*;
use controller_plugin::ControllerPlugin;
use game::resources::GameRule;
use game::systems::{
    bag_system, collide_system, gravity_system, input_system, next_system, spawn_board_system,
    spawn_next_mino_system,
};

fn main() {
    let board_config = config::load_board_config();
    let controller = config::load_controller_config();

    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(GameRule::from(board_config))
        .insert_resource(controller)
        .add_plugins(ControllerPlugin)
        .add_systems(
            Startup,
            (
                spawn_board_system,
                bag_system,
                next_system,
                spawn_next_mino_system,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                input_system.after(controller_plugin::input_system),
                gravity_system,
                collide_system,
            )
                .chain(),
        )
        .run();
}
