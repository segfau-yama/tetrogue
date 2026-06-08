use crate::config::PlayerCommand;
use crate::game::components::Direction;
use crate::game::components::{
    Active, Board, Fix, HardDrop, Hold, HoldRequest, HoldUsed, Kind, LockDown, Mino, Move, Player,
    Position, Rotate, Rotation,
};
use crate::game::resources::{CommandInput, GameRule};
use crate::game::rules::spawn_position;
use bevy::prelude::*;

pub(crate) fn hold_system(
    mut commands: Commands,
    rule: Res<GameRule>,
    board_query: Query<(Entity, &Player, Option<&HoldUsed>), With<Board>>,
    active_query: Query<(Entity, &Player), (With<Mino>, With<Active>, With<HoldRequest>)>,
    hold_query: Query<(Entity, &Player), (With<Mino>, With<Hold>, Without<Active>)>,
    kind_query: Query<&Kind, With<Mino>>,
    input: Res<CommandInput>,
) {
    if !matches!(input.command, PlayerCommand::Hold) {
        return;
    }

    for (active_entity, player) in &active_query {
        let Some((board_entity, _, hold_used)) =
            board_query.iter().find(|(_, owner, _)| owner == &player)
        else {
            continue;
        };

        if hold_used.is_some() {
            commands.entity(active_entity).remove::<HoldRequest>();
            continue;
        }

        let hold_entity = hold_query
            .iter()
            .find(|(_, owner)| owner == &player)
            .map(|(entity, _)| entity);

        commands
            .entity(active_entity)
            .remove::<(
                Active,
                Position,
                Rotation,
                Move,
                Rotate,
                LockDown,
                HoldRequest,
                HardDrop,
                Fix,
            )>()
            .insert(Hold);

        if let Some(hold_entity) = hold_entity {
            let held_kind = kind_query
                .get(hold_entity)
                .expect("Hold mino must have Kind");
            commands.entity(hold_entity).remove::<Hold>().insert((
                Active,
                spawn_position(held_kind.mino, rule.board_width, rule.board_hidden_height),
                Rotation {
                    direction: Direction::North,
                },
                Move::default(),
                Rotate::default(),
            ));
        }

        commands.entity(board_entity).insert(HoldUsed);
    }
}
