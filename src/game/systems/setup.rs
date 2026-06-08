use crate::game::components::{Board, Gravity, Matrix, Player};
use crate::game::resources::GameRule;
use crate::game::rules::empty_cell;
use bevy::prelude::*;
use ndarray::Array2;

pub(crate) fn spawn_board_system(mut commands: Commands, rule: Res<GameRule>) {
    commands.spawn((
        Player { id: 0 },
        Board,
        Matrix {
            cells: Array2::from_elem(
                (
                    rule.board_visible_height + rule.board_hidden_height,
                    rule.board_width,
                ),
                empty_cell(),
            ),
        },
        Gravity,
    ));
}
