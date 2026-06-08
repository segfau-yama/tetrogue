use crate::game::components::{Active, Fix, HardDrop, Mino, Move};
use crate::game::resources::CommandInput;
use bevy::prelude::*;

pub(crate) fn gravity_system(
    input: Res<CommandInput>,
    mut active_query: Query<
        (&mut Move, Option<&HardDrop>),
        (With<Mino>, With<Active>, Without<Fix>),
    >,
) {
    if !input.advance_tick {
        return;
    }

    for (mut movement, hard_drop) in &mut active_query {
        if hard_drop.is_none() && movement.dy == 0 {
            movement.dy += 1;
        }
    }
}
