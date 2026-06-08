use crate::game::components::{Kind, Matrix, Position, Rotation};
use crate::game::rules::shape::{empty_cell, mino_cells};

pub(crate) fn collides(
    matrix: &Matrix,
    kind: Kind,
    position: Position,
    rotation: Rotation,
) -> bool {
    for (dx, dy, active_cell) in mino_cells(kind.mino, rotation.direction) {
        let x = position.x + dx;
        let y = position.y + dy;

        if x < 0 || x >= matrix.width() as i32 || y >= matrix.height() as i32 {
            return true;
        }

        if y >= 0 {
            let merged = matrix.get(x, y).unwrap_or_else(empty_cell) + active_cell;
            if merged.re != 0 && merged.im != 0 {
                return true;
            }
        }
    }
    false
}
