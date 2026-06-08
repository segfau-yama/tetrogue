use crate::game::components::{
    Active, Board, Fix, Kind, LockDown, Matrix, Mino, Player, Position, Rotation,
};
use crate::game::resources::GameRule;
use crate::game::rules::collides;
use bevy::prelude::*;

pub(crate) fn lock_down_system(
    mut commands: Commands,
    rule: Res<GameRule>,
    mut active_query: Query<
        (
            Entity,
            &Player,
            &Kind,
            &Position,
            &Rotation,
            Option<&mut LockDown>,
        ),
        (With<Mino>, With<Active>, Without<Fix>),
    >,
    board_query: Query<(&Player, &Matrix), With<Board>>,
) {
    for (entity, player, kind, position, rotation, lock_down) in &mut active_query {
        let Some((_, matrix)) = board_query.iter().find(|(owner, _)| owner == &player) else {
            continue;
        };

        let grounded = collides(
            matrix,
            *kind,
            Position {
                x: position.x,
                y: position.y + 1,
            },
            *rotation,
        );

        if !grounded {
            commands.entity(entity).remove::<LockDown>();
            continue;
        }

        if let Some(mut lock_down) = lock_down {
            lock_down.turns += 1;
            if lock_down.turns >= rule.lock_down_turns {
                commands.entity(entity).insert(Fix);
            }
        } else {
            commands.entity(entity).insert(LockDown { turns: 0 });
        }
    }
}
