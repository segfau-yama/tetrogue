use crate::game::components::{
    Active, Board, Collision, Direction, Kind, Matrix, Mino, MinoKind, Player, Position, Rotation,
};
use bevy::prelude::*;

pub(crate) fn collide_system(
    board_query: Query<(&Player, &Matrix), With<Board>>,
    mut active_query: Query<
        (&Player, &Kind, &Position, &Rotation, &mut Collision),
        (With<Mino>, With<Active>),
    >,
) {
    for (player, kind, position, rotation, mut collision) in &mut active_query {
        let Some((_, matrix)) = board_query.iter().find(|(owner, _)| owner == &player) else {
            continue;
        };

        let base_cells = match kind.0 {
            MinoKind::I => &[(0, 1), (1, 1), (2, 1), (3, 1)][..],
            MinoKind::O => &[(0, 0), (1, 0), (0, 1), (1, 1)],
            MinoKind::T => &[(1, 0), (0, 1), (1, 1), (2, 1)],
            MinoKind::S => &[(1, 0), (2, 0), (0, 1), (1, 1)],
            MinoKind::Z => &[(0, 0), (1, 0), (1, 1), (2, 1)],
            MinoKind::J => &[(0, 0), (0, 1), (1, 1), (2, 1)],
            MinoKind::L => &[(2, 0), (0, 1), (1, 1), (2, 1)],
        };
        let size = if matches!(kind.0, MinoKind::I) { 4 } else { 3 };

        collision.0 = false;
        for &(dj, di) in base_cells {
            let (dj, di) = match (kind.0, rotation.0) {
                (MinoKind::O, _) | 
                (_, Direction::North) => (dj, di),
                (_, Direction::East) => (size - 1 - di, dj),
                (_, Direction::South) => (size - 1 - dj, size - 1 - di),
                (_, Direction::West) => (di, size - 1 - dj),
            };
            let x = position.x + dj;
            let y = position.y + di;

            if x < 0 || x >= matrix.width() as i32 || y >= matrix.height() as i32 {
                collision.0 = true;
                break;
            }

            if y >= 0 && matches!(matrix.get(x, y), Some(cell) if cell.im != 0) {
                collision.0 = true;
                break;
            }
        }
    }
}
