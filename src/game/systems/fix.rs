use crate::game::components::{
    Active, Board, Fix, HoldUsed, Kind, Matrix, Mino, Player, Position, Rotation,
};
use crate::game::rules::{fixed_cell, mino_cells};
use bevy::prelude::*;

pub(crate) fn fix_mino_system(
    mut commands: Commands,
    mut board_query: Query<(Entity, &Player, &mut Matrix), With<Board>>,
    active_query: Query<
        (Entity, &Player, &Kind, &Position, &Rotation),
        (With<Mino>, With<Active>, With<Fix>),
    >,
) {
    for (entity, player, kind, position, rotation) in &active_query {
        let Some((board_entity, _, mut matrix)) = board_query
            .iter_mut()
            .find(|(_, owner, _)| owner == &player)
        else {
            continue;
        };

        for (dx, dy, cell) in mino_cells(kind.mino, rotation.direction) {
            matrix.set(position.x + dx, position.y + dy, fixed_cell(cell.re));
        }

        commands.entity(entity).despawn();
        commands.entity(board_entity).remove::<HoldUsed>();
    }
}
