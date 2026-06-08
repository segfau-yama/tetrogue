use crate::game::components::{Bag, Board, Kind, Mino, MinoKind, Next, Player};
use crate::game::resources::GameRule;
use bevy::prelude::*;
use rand::seq::SliceRandom;

pub(crate) fn bag_system(
    mut commands: Commands,
    rule: Res<GameRule>,
    board_query: Query<&Player, With<Board>>,
    next_query: Query<&Player, (With<Mino>, With<Next>)>,
    bag_query: Query<&Player, (With<Mino>, With<Bag>)>,
) {
    for player in &board_query {
        let next_count = next_query.iter().filter(|owner| *owner == player).count();
        let bag_count = bag_query.iter().filter(|owner| *owner == player).count();

        if next_count > rule.next_visible_count || bag_count > 0 {
            continue;
        }

        let mut kinds = MinoKind::ALL;
        let mut rng = rand::rng();
        kinds.shuffle(&mut rng);

        for (order, kind) in kinds.into_iter().enumerate() {
            commands.spawn((
                Mino,
                *player,
                Kind { mino: kind },
                Bag { order: order as u8 },
            ));
        }
    }
}
