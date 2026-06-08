use crate::game::components::{
    Active, Board, Kind, Matrix, Mino, Player, Position, Rotate, RotateDirection, Rotation,
};
use crate::game::rules::collides;
use bevy::prelude::*;

pub(crate) fn rotate_system(
    mut active_query: Query<
        (&Player, &Kind, &mut Position, &mut Rotation, &mut Rotate),
        (With<Mino>, With<Active>),
    >,
    board_query: Query<(&Player, &Matrix), With<Board>>,
) {
    for (player, kind, mut position, mut rotation, mut rotate) in &mut active_query {
        if matches!(rotate.direction, RotateDirection::None) {
            continue;
        }

        let Some((_, matrix)) = board_query.iter().find(|(owner, _)| owner == &player) else {
            rotate.direction = RotateDirection::None;
            continue;
        };

        let new_rotation = Rotation {
            direction: rotation.direction.rotate(rotate.direction),
        };
        let kicks = [(0, 0), (-1, 0), (1, 0), (0, -1)];
        for (dx, dy) in kicks {
            let candidate = Position {
                x: position.x + dx,
                y: position.y + dy,
            };
            if !collides(matrix, *kind, candidate, new_rotation) {
                *position = candidate;
                *rotation = new_rotation;
                break;
            }
        }

        rotate.direction = RotateDirection::None;
    }
}
