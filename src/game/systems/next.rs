use crate::game::components::{Bag, Board, Mino, Next, Player};
use crate::game::resources::GameRule;
use bevy::prelude::*;

pub(crate) fn next_system(
    mut commands: Commands,
    rule: Res<GameRule>,
    board_query: Query<&Player, With<Board>>,
    next_query: Query<(&Player, &Next), (With<Mino>, Without<Bag>)>,
    bag_query: Query<(Entity, &Player, &Bag), With<Mino>>,
) {
    for player in &board_query {
        let next_count = next_query
            .iter()
            .filter(|(owner, _)| *owner == player)
            .count();
        if next_count > rule.next_visible_count {
            continue;
        }

        let mut bags = bag_query
            .iter()
            .filter(|(_, owner, _)| *owner == player)
            .collect::<Vec<_>>();
        bags.sort_by_key(|(_, _, bag)| bag.order);

        let mut next_order = next_query
            .iter()
            .filter(|(owner, _)| *owner == player)
            .map(|(_, next)| next.order)
            .max()
            .map_or(0, |order| order + 1);

        for (entity, _, _) in bags {
            commands
                .entity(entity)
                .remove::<Bag>()
                .insert(Next { order: next_order });
            next_order += 1;
        }
    }
}
