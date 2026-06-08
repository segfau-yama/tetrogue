use crate::config::PlayerCommand;
use crate::game::components::{Active, HardDrop, HoldRequest, Mino, Move, Rotate, RotateDirection};
use crate::game::resources::{CommandInput, GameStatus};
use bevy::prelude::*;

pub(crate) fn input_system(
    mut commands: Commands,
    mut input: ResMut<CommandInput>,
    mut status: ResMut<GameStatus>,
    mut active_query: Query<(Entity, &mut Move, &mut Rotate), (With<Mino>, With<Active>)>,
) {
    if matches!(input.command, PlayerCommand::Quit) {
        status.should_exit = true;
        input.clear();
        return;
    }

    let command = input.command;
    if matches!(command, PlayerCommand::None | PlayerCommand::Tick) {
        return;
    }

    for (entity, mut movement, mut rotate) in &mut active_query {
        match command {
            PlayerCommand::Left => movement.dx -= 1,
            PlayerCommand::Right => movement.dx += 1,
            PlayerCommand::SoftDrop => movement.dy += 1,
            PlayerCommand::RotateCw => rotate.direction = RotateDirection::Cw,
            PlayerCommand::RotateCcw => rotate.direction = RotateDirection::Ccw,
            PlayerCommand::RotateHalf => rotate.direction = RotateDirection::Half,
            PlayerCommand::Hold => {
                commands.entity(entity).insert(HoldRequest);
            }
            PlayerCommand::HardDrop => {
                commands.entity(entity).insert(HardDrop);
            }
            PlayerCommand::None | PlayerCommand::Tick | PlayerCommand::Quit => {}
        }
    }
}
