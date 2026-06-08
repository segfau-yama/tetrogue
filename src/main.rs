mod config;
mod game;
mod render;

use bevy::prelude::*;
use game::resources::{CommandInput, GameRule, GameStatus};
use game::systems::{
    bag_system, fix_mino_system, gravity_system, hard_drop_system, hold_system, input_system,
    line_clear_system, lock_down_system, move_system, next_system, rotate_system,
    spawn_board_system, spawn_next_mino_system,
};
use render::cli::render_system;
use std::io::{self, Write};

fn main() {
    let board_config = config::load_board_config();
    let control_config = config::load_control_config();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(GameRule::from(board_config))
        .insert_resource(CommandInput::default())
        .insert_resource(GameStatus::default())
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
                input_system,
                hold_system,
                rotate_system,
                hard_drop_system,
                gravity_system,
                move_system,
                lock_down_system,
                fix_mino_system,
                line_clear_system,
                bag_system,
                next_system,
                spawn_next_mino_system,
                render_system,
            )
                .chain(),
        );

    app.update();

    loop {
        if app.world().resource::<GameStatus>().should_exit {
            break;
        }

        print!("{}", control_config.prompt());
        io::stdout().flush().expect("failed to flush stdout");

        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() {
            break;
        }

        let command = control_config.command_from_input(&line);
        app.world_mut().resource_mut::<CommandInput>().set(command);
        app.update();
    }
}
