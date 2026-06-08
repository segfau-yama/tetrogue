use crate::game::CellValue;
use crate::game::components::{Direction, MinoKind, Position};
use ndarray::{Array2, arr2};
use num_complex::Complex;

pub(crate) fn empty_cell() -> CellValue {
    Complex::new(0, 0)
}

fn active_cell(id: i8) -> CellValue {
    Complex::new(id, 0)
}

pub(crate) fn fixed_cell(id: i8) -> CellValue {
    Complex::new(0, id)
}

pub(crate) fn cell_symbol(cell: CellValue) -> char {
    if cell.re != 0 {
        return MinoKind::from_id(cell.re).map_or('?', MinoKind::symbol);
    }
    if cell.im != 0 {
        return MinoKind::from_id(cell.im).map_or('?', MinoKind::symbol);
    }
    '.'
}

pub(crate) fn spawn_position(kind: MinoKind, board_width: usize, hidden_height: usize) -> Position {
    let width = mino_matrix(kind, Direction::North).ncols() as i32;
    Position {
        x: (board_width as i32 - width) / 2,
        y: hidden_height as i32 - 2,
    }
}

pub(crate) fn mino_cells(kind: MinoKind, direction: Direction) -> Vec<(i32, i32, CellValue)> {
    mino_matrix(kind, direction)
        .indexed_iter()
        .filter_map(|((y, x), cell)| (cell.re != 0).then_some((x as i32, y as i32, *cell)))
        .collect()
}

pub(crate) fn mino_matrix(kind: MinoKind, direction: Direction) -> Array2<CellValue> {
    let base = base_mino_matrix(kind);

    if matches!(kind, MinoKind::O) {
        return base;
    }

    match direction {
        Direction::North => base,
        Direction::East => rotate_cw(&base),
        Direction::South => rotate_half(&base),
        Direction::West => rotate_ccw(&base),
    }
}

fn base_mino_matrix(kind: MinoKind) -> Array2<CellValue> {
    let id = kind.id();
    let shape = match kind {
        MinoKind::I => arr2(&[[0, 0, 0, 0], [id, id, id, id], [0, 0, 0, 0], [0, 0, 0, 0]]),
        MinoKind::O => arr2(&[[id, id, 0], [id, id, 0], [0, 0, 0]]),
        MinoKind::T => arr2(&[[0, id, 0], [id, id, id], [0, 0, 0]]),
        MinoKind::S => arr2(&[[0, id, id], [id, id, 0], [0, 0, 0]]),
        MinoKind::Z => arr2(&[[id, id, 0], [0, id, id], [0, 0, 0]]),
        MinoKind::J => arr2(&[[id, 0, 0], [id, id, id], [0, 0, 0]]),
        MinoKind::L => arr2(&[[0, 0, id], [id, id, id], [0, 0, 0]]),
    };
    shape.mapv(|value| {
        if value == 0 {
            empty_cell()
        } else {
            active_cell(value)
        }
    })
}

fn rotate_cw(matrix: &Array2<CellValue>) -> Array2<CellValue> {
    let (rows, cols) = matrix.dim();
    let mut rotated = Array2::from_elem((cols, rows), empty_cell());
    for y in 0..rows {
        for x in 0..cols {
            rotated[(x, rows - 1 - y)] = matrix[(y, x)];
        }
    }
    rotated
}

fn rotate_ccw(matrix: &Array2<CellValue>) -> Array2<CellValue> {
    let (rows, cols) = matrix.dim();
    let mut rotated = Array2::from_elem((cols, rows), empty_cell());
    for y in 0..rows {
        for x in 0..cols {
            rotated[(cols - 1 - x, y)] = matrix[(y, x)];
        }
    }
    rotated
}

fn rotate_half(matrix: &Array2<CellValue>) -> Array2<CellValue> {
    rotate_cw(&rotate_cw(matrix))
}
