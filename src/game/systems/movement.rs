use crate::game::components::{
    Active, Board, Fix, HardDrop, Kind, Matrix, Mino, Move, Player, Position, Rotation,
};
use crate::game::rules::collides;
use bevy::prelude::*;

pub(crate) fn hard_drop_system(
    mut commands: Commands,
    mut active_query: Query<
        (Entity, &Player, &Kind, &mut Position, &Rotation),
        (With<Mino>, With<Active>, With<HardDrop>),
    >,
    board_query: Query<(&Player, &Matrix), With<Board>>,
) {
    for (entity, player, kind, mut position, rotation) in &mut active_query {
        let Some((_, matrix)) = board_query.iter().find(|(owner, _)| owner == &player) else {
            commands.entity(entity).remove::<HardDrop>();
            continue;
        };

        while !collides(
            matrix,
            *kind,
            Position {
                x: position.x,
                y: position.y + 1,
            },
            *rotation,
        ) {
            position.y += 1;
        }

        commands.entity(entity).remove::<HardDrop>().insert(Fix);
    }
}

pub(crate) fn move_system(
    mut active_query: Query<
        (&Player, &Kind, &mut Position, &Rotation, &mut Move),
        (With<Mino>, With<Active>, Without<Fix>),
    >,
    board_query: Query<(&Player, &Matrix), With<Board>>,
) {
    for (player, kind, mut position, rotation, mut movement) in &mut active_query {
        let Some((_, matrix)) = board_query.iter().find(|(owner, _)| owner == &player) else {
            *movement = Move::default();
            continue;
        };

        if movement.dx != 0 {
            let candidate = Position {
                x: position.x + movement.dx,
                y: position.y,
            };
            if !collides(matrix, *kind, candidate, *rotation) {
                position.x = candidate.x;
            }
        }

        if movement.dy != 0 {
            let candidate = Position {
                x: position.x,
                y: position.y + movement.dy,
            };
            if !collides(matrix, *kind, candidate, *rotation) {
                position.y = candidate.y;
            }
        }

        *movement = Move::default();
    }
}
