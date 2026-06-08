use crate::game::components::{Board, Matrix};
use crate::game::rules::empty_cell;
use bevy::prelude::*;
use ndarray::Array2;

pub(crate) fn line_clear_system(mut board_query: Query<&mut Matrix, With<Board>>) {
    for mut matrix in &mut board_query {
        let width = matrix.width();
        let height = matrix.height();
        let mut rows = Vec::new();
        for y in 0..height {
            let full = (0..width).all(|x| matrix.cells[(y, x)].im != 0);
            if !full {
                rows.push((0..width).map(|x| matrix.cells[(y, x)]).collect::<Vec<_>>());
            }
        }

        let cleared = height - rows.len();
        if cleared == 0 {
            continue;
        }

        let mut new_cells = Array2::from_elem((height, width), empty_cell());
        for (row_index, row) in rows.into_iter().enumerate() {
            let y = cleared + row_index;
            for (x, cell) in row.into_iter().enumerate() {
                new_cells[(y, x)] = cell;
            }
        }
        matrix.cells = new_cells;
    }
}
