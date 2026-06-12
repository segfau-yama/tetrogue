use crate::game::components::Direction;
use crate::game::components::{
    Active, Board, Collision, GameOver, Kind, Matrix, Mino, Move, Next, Player, Rotate, Rotation,
};
use crate::game::resources::GameRule;
use crate::game::rules::{collides, spawn_position};
use bevy::prelude::*;

pub(crate) fn spawn_next_mino_system(
    mut commands: Commands,
    rule: Res<GameRule>,
    board_query: Query<(&Player, &Matrix, Entity), (With<Board>, Without<GameOver>)>,
    active_query: Query<&Player, (With<Mino>, With<Active>)>,
    next_query: Query<(Entity, &Player, &Kind, &Next), With<Mino>>,
) {
    for (player, matrix, board_entity) in &board_query {
        if active_query.iter().any(|owner| owner == player) {
            continue;
        }

        let Some((entity, _, kind, _)) = next_query
            .iter()
            .filter(|(_, owner, _, _)| *owner == player)
            .min_by_key(|(_, _, _, next)| next.0)
        else {
            continue;
        };

        let position = spawn_position(kind.0, rule.board_width, rule.board_hidden_height);
        let rotation = Rotation(Direction::North);

        if collides(matrix, *kind, position, rotation) {
            commands.entity(board_entity).insert(GameOver);
            continue;
        }

        commands.entity(entity).remove::<Next>().insert((
            Active,
            position,
            rotation,
            Collision::default(),
            Move::default(),
            Rotate::default(),
        ));
    }
}
